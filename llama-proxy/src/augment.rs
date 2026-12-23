//! Augment backend integration
//!
//! Enriches incoming user requests by calling a fast LLM backend
//! to generate additional context before forwarding to the main backend.

use crate::config::AugmentBackendConfig;
use crate::prompt_cache::{self, Refresh};
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use tokio::sync::OnceCell;

/// User turns whose block is remembered; the least recently used goes first. A block is a
/// few KB, so this is some MB at most.
const REMEMBERED_TURNS: usize = 2048;

/// The block added to one user turn, or `None` when the side model failed or had nothing to
/// say. Unset while the side model is still answering.
type Block = Arc<OnceCell<Option<Arc<str>>>>;

/// Blocks already added to user turns.
///
/// The client never sees a block, so it sends every earlier message back without it. Unless
/// the proxy puts the same bytes back, each request differs from the previous one early on
/// and the backend's prefix cache is lost from there.
#[derive(Default)]
pub struct TurnMemory {
    turns: HashMap<u64, (Block, u64)>,
    clock: u64,
}

impl TurnMemory {
    fn get(&mut self, key: u64) -> Option<Block> {
        self.clock += 1;
        let (block, used) = self.turns.get_mut(&key)?;
        *used = self.clock;
        Some(Arc::clone(block))
    }

    fn get_or_create(&mut self, key: u64) -> Block {
        if let Some(block) = self.get(key) {
            return block;
        }
        if self.turns.len() >= REMEMBERED_TURNS {
            if let Some(oldest) = self.turns.iter().min_by_key(|(_, (_, used))| *used).map(|(k, _)| *k) {
                self.turns.remove(&oldest);
            }
        }
        let block = Block::default();
        self.turns.insert(key, (Arc::clone(&block), self.clock));
        block
    }
}

/// What the augmenter did, rendered on `/proxy/metrics`.
#[derive(Default)]
pub struct AugmentCounters {
    /// Side-model calls started: one per user message.
    pub calls: AtomicU64,
    /// Calls that failed; the request went on without a block.
    pub failures: AtomicU64,
    /// Requests augmented from remembered blocks alone, without a side call of their own.
    pub reused: AtomicU64,
}

/// A request with its blocks in place.
pub struct Augmented {
    pub request: serde_json::Value,
    /// Side-model input plus the new block, when this request is the one that asked for it.
    pub new_text: Option<String>,
}

/// Augment backend client
pub struct AugmentBackend {
    pub url: String,
    pub model: String,
    pub prompt_file: String,
    pub request_prompt_file: String,
    pub http_client: reqwest::Client,
    pub memory: Mutex<TurnMemory>,
    pub counters: AugmentCounters,
}

impl AugmentBackend {
    /// Create from config
    pub fn from_config(config: &AugmentBackendConfig) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        let http_client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(config.timeout_secs))
            .build()?;

        Ok(Self {
            url: config.url.trim_end_matches('/').to_string(),
            model: config.model.clone(),
            prompt_file: config.prompt_file.clone(),
            request_prompt_file: config.request_prompt_file.clone(),
            http_client,
            memory: Mutex::default(),
            counters: AugmentCounters::default(),
        })
    }

    /// Add the side model's context to every user turn of `request`. `None` means there is
    /// nothing to add and the original bytes should be forwarded.
    ///
    /// The side model is asked once per user turn, by the request in which that turn is the
    /// newest thing in the conversation. Later requests reuse the answer, so everything
    /// already sent stays byte-identical. A turn the proxy has no block for (it restarted, or
    /// the side model failed) stays without one: adding it later would change the past.
    pub async fn augment(&self, request: &serde_json::Value) -> Option<Augmented> {
        let turns = user_turns(request);
        let newest = turns.last()?;

        // A turn's key covers what the side model is shown for it: the user's words up to and
        // including that turn. Assistant and tool text stay out, clients prune those.
        let mut hasher = DefaultHasher::new();
        let mut blocks: Vec<Option<Block>> = Vec::with_capacity(turns.len());
        let mut newest_key = 0;
        for turn in &turns {
            turn.text.hash(&mut hasher);
            newest_key = hasher.finish();
            blocks.push(self.memory().get(newest_key));
        }

        let mut new_text = None;
        let mut asked = false;
        if is_waiting_for_an_answer(request, newest.index) {
            let block = self.memory().get_or_create(newest_key);
            // Identical concurrent requests wait here for the one call.
            block
                .get_or_init(|| async {
                    asked = true;
                    let user_content = turns.iter().map(|t| t.text.as_str()).collect::<Vec<_>>().join("\n");
                    let block = self.ask(&user_content).await?;
                    new_text = Some(format!("{user_content}{block}"));
                    Some(block.into())
                })
                .await;
            blocks.pop();
            blocks.push(Some(block));
        }

        let mut augmented: Option<serde_json::Value> = None;
        for (turn, block) in turns.iter().zip(&blocks) {
            if let Some(Some(text)) = block.as_ref().and_then(|b| b.get()) {
                append_block(augmented.get_or_insert_with(|| request.clone()), turn.index, text);
            }
        }
        if augmented.is_some() && !asked {
            self.counters.reused.fetch_add(1, Ordering::Relaxed);
        }
        augmented.map(|request| Augmented { request, new_text })
    }

    fn memory(&self) -> std::sync::MutexGuard<'_, TurnMemory> {
        self.memory.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Ask the side model and build the block. Fails open: the extra context is optional, the
    /// request is not.
    async fn ask(&self, user_content: &str) -> Option<String> {
        tracing::info!(content_length = user_content.len(), "Calling augment-backend");
        self.counters.calls.fetch_add(1, Ordering::Relaxed);
        let augmentation = match self.get_augmentation(user_content).await {
            Ok(text) if text.is_empty() => return None,
            Ok(text) => text,
            Err(e) => {
                self.counters.failures.fetch_add(1, Ordering::Relaxed);
                tracing::warn!(error = %e, "Augment backend failed, this user message goes on without augmentation");
                return None;
            }
        };
        tracing::info!(augmentation_length = augmentation.len(), "Received augmentation");
        let request_prompt = self.load_request_prompt().await.unwrap_or_else(|e| {
            tracing::warn!(error = %e, "Failed to load request_prompt, using empty string");
            String::new()
        });
        Some(format_block(&request_prompt, &augmentation))
    }

    /// Load and return the request prompt file contents
    ///
    /// Async fs (task 48 carry): this runs on the request path, so a sync read
    /// would block a runtime worker. Matches the async `load_backend_prompt` sibling.
    pub async fn load_request_prompt(&self) -> Result<String, std::io::Error> {
        tokio::fs::read_to_string(&self.request_prompt_file).await
    }

    /// Get augmentation text for the given user content.
    /// Loads backend_prompt.md, combines with user content, calls augment backend,
    /// and returns the extracted text from the response.
    pub async fn get_augmentation(&self, user_content: &str) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        // Load backend prompt through the shared mtime-checked cache
        // (empty string on failure)
        let backend_prompt = self.load_backend_prompt().await;

        // Combine backend_prompt + user_content
        let combined = format!("{}\n\n{}", backend_prompt, user_content);

        // Build a simple non-tool-calling chat completion request
        let request = serde_json::json!({
            "model": self.model,
            "messages": [
                {
                    "role": "user",
                    "content": combined
                }
            ],
            "stream": false
        });

        let url = format!("{}/v1/chat/completions", self.url);

        tracing::debug!(url = %url, model = %self.model, "Sending request to augment backend");

        let response = self.http_client.post(&url).json(&request).send().await?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            tracing::debug!(status = %status, body = %body, "Augment backend returned non-success response");
            return Err(format!("Augment backend returned {}: {}", status, clip_error_body(&body)).into());
        }

        let body: serde_json::Value = response.json().await?;

        // Extract text from response (supports OpenAI and Anthropic format)
        extract_response_text(&body)
    }

    /// Backend prompt via the shared mtime-checked cache; `tokio::fs` reads so
    /// the async request path never blocks the runtime on disk.
    async fn load_backend_prompt(&self) -> String {
        let path = Path::new(&self.prompt_file);
        let cache = prompt_cache::shared(path).await;
        match cache.refresh(path).await {
            Refresh::Reloaded { text, .. } => text,
            Refresh::Empty => String::new(),
            Refresh::Unchanged => cache.text().await,
            Refresh::Failed(e) => {
                tracing::warn!(error = %e, file = %self.prompt_file, "Failed to load backend prompt, using empty string");
                String::new()
            }
        }
    }
}

/// First 300 CHARS (not bytes - CJK-safe) of an augment backend error body,
/// with the repo's `...` truncation marker. Errors from this module are
/// logged at WARN, so an unbounded backend body must never ride along. Full body goes to
/// `tracing::debug!`.
fn clip_error_body(body: &str) -> String {
    const MAX_CHARS: usize = 300;
    let mut chars = body.chars();
    let kept: String = chars.by_ref().take(MAX_CHARS).collect();
    if chars.next().is_some() {
        format!("{kept}...")
    } else {
        kept
    }
}

/// Extract text content from an OpenAI or Anthropic API response body
fn extract_response_text(body: &serde_json::Value) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    // Try OpenAI format: choices[0].message.content
    if let Some(choices) = body.get("choices").and_then(|c| c.as_array()) {
        if let Some(first) = choices.first() {
            if let Some(content) = first.get("message").and_then(|m| m.get("content")).and_then(|c| c.as_str()) {
                return Ok(content.to_string());
            }
        }
    }

    // Try Anthropic format: content[].text
    if let Some(content) = body.get("content").and_then(|c| c.as_array()) {
        let text: String = content
            .iter()
            .filter_map(|block| {
                if block.get("type").and_then(|t| t.as_str()) == Some("text") {
                    block.get("text").and_then(|t| t.as_str()).map(|s| s.to_string())
                } else {
                    None
                }
            })
            .collect::<Vec<_>>()
            .join("\n");

        if !text.is_empty() {
            return Ok(text);
        }
    }

    tracing::debug!(body = %body, "Could not extract text from augment backend response");
    Err(format!(
        "Could not extract text from augment backend response: {}",
        clip_error_body(&body.to_string())
    )
    .into())
}

/// One message a user wrote.
#[derive(Debug, PartialEq)]
struct UserTurn {
    /// Position in `messages`.
    index: usize,
    /// Its text parts, joined by newlines.
    text: String,
}

/// Every message a user wrote, oldest first, read from the raw JSON of either API.
///
/// The Anthropic API sends tool results as `role: "user"` messages, often with a client
/// reminder as extra text. Those are steps of the agent, not user turns, so any message
/// holding a `tool_result` block is left out. So is a message without text.
fn user_turns(request: &serde_json::Value) -> Vec<UserTurn> {
    let Some(messages) = request.get("messages").and_then(|m| m.as_array()) else {
        return Vec::new();
    };
    messages
        .iter()
        .enumerate()
        .filter(|(_, m)| m.get("role").and_then(|r| r.as_str()) == Some("user"))
        .filter_map(|(index, m)| {
            let text = match m.get("content")? {
                serde_json::Value::String(s) => s.clone(),
                serde_json::Value::Array(parts) => {
                    if parts.iter().any(|p| has_type(p, "tool_result")) {
                        return None;
                    }
                    parts
                        .iter()
                        .filter(|p| has_type(p, "text"))
                        .filter_map(|p| p.get("text")?.as_str())
                        .collect::<Vec<_>>()
                        .join("\n")
                }
                _ => return None,
            };
            (!text.is_empty()).then_some(UserTurn { index, text })
        })
        .collect()
}

fn has_type(part: &serde_json::Value, wanted: &str) -> bool {
    part.get("type").and_then(|t| t.as_str()) == Some(wanted)
}

/// True while nothing has answered the user turn at `index` yet: only system messages may
/// follow it. Afterwards the agent is mid-turn.
fn is_waiting_for_an_answer(request: &serde_json::Value, index: usize) -> bool {
    request["messages"].as_array().is_some_and(|messages| {
        messages[index + 1..]
            .iter()
            .all(|m| matches!(m.get("role").and_then(|r| r.as_str()), Some("system" | "developer")))
    })
}

/// The text added to a user message.
fn format_block(request_prompt: &str, augmentation: &str) -> String {
    format!("\n\n{request_prompt}\n\n{augmentation}")
}

/// Append `block` to the message at `index`, editing the raw JSON in place.
///
/// The request is never converted to a typed struct and back: that drops every field the
/// struct does not know, `reasoning_content` on earlier assistant messages included.
/// - string `content`: the block goes onto the end.
/// - array `content`: onto the end of the last text part. If that part's `text` is not a
///   string, or there is no text part, the block becomes a new text part at the end (F-M12:
///   it is never dropped, and an odd part is never changed).
/// - anything else is left alone; [`user_turns`] never points at such a message.
fn append_block(request: &mut serde_json::Value, index: usize, block: &str) {
    match request.pointer_mut(&format!("/messages/{index}/content")) {
        Some(serde_json::Value::String(text)) => text.push_str(block),
        Some(serde_json::Value::Array(parts)) => {
            let last_text = parts.iter_mut().rev().find(|p| has_type(p, "text"));
            if let Some(serde_json::Value::String(text)) = last_text.and_then(|p| p.get_mut("text")) {
                text.push_str(block);
            } else {
                parts.push(serde_json::json!({ "type": "text", "text": block }));
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_response_text_openai() {
        let body = serde_json::json!({
            "choices": [{
                "message": {
                    "role": "assistant",
                    "content": "Hello guy!!!"
                }
            }]
        });
        let result = extract_response_text(&body).unwrap();
        assert_eq!(result, "Hello guy!!!");
    }

    #[test]
    fn test_extract_response_text_anthropic() {
        let body = serde_json::json!({
            "id": "msg_01XFDUDYJgAACzvnptvVoYEL",
            "type": "message",
            "role": "assistant",
            "content": [
                { "type": "text", "text": "Hello guy!!!" }
            ]
        });
        let result = extract_response_text(&body).unwrap();
        assert_eq!(result, "Hello guy!!!");
    }

    #[test]
    fn test_extract_response_text_unknown() {
        let body = serde_json::json!({ "foo": "bar" });
        assert!(extract_response_text(&body).is_err());
    }

    const BLOCK: &str = "\n\nREQ_PROMPT\n\nAUG_TEXT";

    /// What the handler does with one block: append it to the newest user turn.
    fn inject(mut request: serde_json::Value) -> serde_json::Value {
        if let Some(turn) = user_turns(&request).last() {
            append_block(&mut request, turn.index, &format_block("REQ_PROMPT", "AUG_TEXT"));
        }
        request
    }

    #[test]
    fn injection_changes_nothing_but_the_newest_user_message() {
        let input = serde_json::json!({
            "model": "m",
            "x_custom": {"deep": {"nested": [1, 2, 3], "uni": "日本語"}},
            "messages": [
                {"role": "system", "content": "SYS", "x_sys_meta": {"k": [1, 2]}},
                {"role": "user", "content": "first"},
                {"role": "assistant", "content": "", "reasoning_content": "because", "tool_calls": []},
                {"role": "tool", "tool_call_id": "t", "content": "out"},
                {"role": "user", "x_msg": "keep", "content": [
                    {"type": "text", "text": "A"},
                    {"type": "image_url", "image_url": {"url": "u"}, "x_meta": 1},
                    {"type": "text", "text": "こんにちは", "x_part": {"p": true}}
                ]}
            ],
            "stop": "END",
            "top_k": 40
        });

        let output = inject(input.clone());

        let mut expected = input;
        expected["messages"][4]["content"][2]["text"] = serde_json::json!(format!("こんにちは{BLOCK}"));
        assert_eq!(
            serde_json::to_string(&output).unwrap(),
            serde_json::to_string(&expected).unwrap(),
            "every other byte survives, key order included"
        );
    }

    #[test]
    fn string_content_gets_the_block_on_its_end() {
        let output = inject(serde_json::json!({"messages": [{"role": "user", "content": "World"}]}));
        assert_eq!(output["messages"][0]["content"], format!("World{BLOCK}"));
    }

    #[test]
    fn array_content_never_loses_the_block_or_changes_an_odd_part() {
        for odd in [
            serde_json::json!({"type": "text", "text": null}),
            serde_json::json!({"type": "text"}),
            serde_json::json!({"type": "text", "text": 5}),
        ] {
            let output = inject(serde_json::json!({
                "messages": [{"role": "user", "content": [{"type": "text", "text": "A"}, odd]}]
            }));
            assert_eq!(
                output["messages"][0]["content"],
                serde_json::json!([{"type": "text", "text": "A"}, odd, {"type": "text", "text": BLOCK}])
            );
        }
    }

    #[test]
    fn braces_in_the_block_do_not_corrupt_the_request() {
        let evil = "{\"evil\":\"}{\",\"nested\":{\"a\":[1,2]}}";
        let mut request = serde_json::json!({"messages": [{"role": "user", "content": "base"}], "x": 1});
        append_block(&mut request, 0, evil);
        let reparsed: serde_json::Value = serde_json::from_str(&request.to_string()).unwrap();
        assert_eq!(reparsed["messages"][0]["content"], format!("base{evil}"));
        assert_eq!(reparsed["x"], 1);
    }

    #[test]
    fn tool_results_are_not_user_turns() {
        let turns = user_turns(&serde_json::json!({"messages": [
            {"role": "user", "content": [{"type": "text", "text": "a"}, {"type": "text", "text": "b"}]},
            {"role": "assistant", "content": [{"type": "tool_use", "id": "t", "name": "read", "input": {}}]},
            {"role": "user", "content": [
                {"type": "tool_result", "tool_use_id": "t", "content": "out"},
                {"type": "text", "text": "<system-reminder>x</system-reminder>"}
            ]}
        ]}));
        assert_eq!(
            turns,
            [UserTurn {
                index: 0,
                text: "a\nb".to_string()
            }]
        );
    }

    #[test]
    fn requests_without_a_user_turn_are_left_alone() {
        for request in [
            serde_json::json!("not an object"),
            serde_json::json!([1, 2, 3]),
            serde_json::json!({"model": "m"}),
            serde_json::json!({"messages": "nope"}),
            serde_json::json!({"messages": []}),
            serde_json::json!({"messages": [[42], "str", {"role": "assistant", "content": "x"}]}),
            serde_json::json!({"messages": [{"role": "user"}, {"role": "user", "content": null}]}),
            serde_json::json!({"messages": [{"role": "user", "content": 5}, {"role": "user", "content": {"k": 1}}]}),
            serde_json::json!({"messages": [{"role": "user", "content": ""}, {"role": "user", "content": []}]}),
        ] {
            assert_eq!(inject(request.clone()), request);
        }
    }

    #[test]
    fn memory_drops_the_least_recently_used_turn() {
        let mut memory = TurnMemory::default();
        for key in 0..REMEMBERED_TURNS as u64 {
            memory.get_or_create(key);
        }
        assert!(memory.get(0).is_some(), "a lookup counts as use");
        memory.get_or_create(u64::MAX);
        assert_eq!(memory.turns.len(), REMEMBERED_TURNS);
        assert!(memory.get(0).is_some());
        assert!(memory.get(1).is_none(), "turn 1 was the oldest");
    }

    #[test]
    fn only_an_unanswered_user_turn_may_ask() {
        let request = serde_json::json!({"messages": [
            {"role": "user", "content": "a"},
            {"role": "assistant", "content": "b"},
            {"role": "user", "content": "c"},
            {"role": "system", "content": "d"}
        ]});
        assert!(!is_waiting_for_an_answer(&request, 0));
        assert!(is_waiting_for_an_answer(&request, 2));
    }

    // --- task 47 / F-M14: async fs + mtime-checked prompt cache ---

    fn mtime(seconds: u64) -> std::time::SystemTime {
        std::time::UNIX_EPOCH + std::time::Duration::from_secs(seconds)
    }

    fn write_with_mtime(path: &std::path::Path, content: &str, modified: std::time::SystemTime) {
        std::fs::write(path, content).unwrap();
        let file = std::fs::OpenOptions::new().write(true).open(path).unwrap();
        file.set_times(std::fs::FileTimes::new().set_modified(modified)).unwrap();
    }

    async fn spawn_recording_augment_backend() -> (String, tokio::sync::mpsc::UnboundedReceiver<serde_json::Value>) {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        use tokio::net::TcpListener;
        use tokio::sync::mpsc;

        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let (tx, rx) = mpsc::unbounded_channel();
        tokio::spawn(async move {
            loop {
                let Ok((sock, _)) = listener.accept().await else { return };
                let tx = tx.clone();
                tokio::spawn(async move {
                    let mut sock = sock;
                    let mut head: Vec<u8> = Vec::new();
                    let mut byte = [0u8; 1];
                    loop {
                        match sock.read(&mut byte).await {
                            Ok(0) => return,
                            Ok(_) => {
                                head.push(byte[0]);
                                if head.windows(4).any(|w| w == b"\r\n\r\n") {
                                    break;
                                }
                            }
                            Err(_) => return,
                        }
                    }
                    let content_length = String::from_utf8_lossy(&head)
                        .lines()
                        .find(|l| l.to_ascii_lowercase().starts_with("content-length:"))
                        .and_then(|l| l.split(':').nth(1))
                        .and_then(|v| v.trim().parse::<usize>().ok())
                        .unwrap_or(0);
                    let mut body = vec![0u8; content_length];
                    if content_length > 0 && sock.read_exact(&mut body).await.is_err() {
                        return;
                    }
                    if let Ok(parsed) = serde_json::from_slice::<serde_json::Value>(&body) {
                        let _ = tx.send(parsed);
                    }
                    let resp_body = r#"{"choices":[{"message":{"role":"assistant","content":"AUGMENTED"}}]}"#;
                    let response = format!(
                        "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
                        resp_body.len(),
                        resp_body
                    );
                    let _ = sock.write_all(response.as_bytes()).await;
                    let _ = sock.shutdown().await;
                });
            }
        });
        (format!("http://{addr}"), rx)
    }

    async fn first_message_content(rx: &mut tokio::sync::mpsc::UnboundedReceiver<serde_json::Value>) -> String {
        let request = tokio::time::timeout(std::time::Duration::from_secs(5), rx.recv())
            .await
            .expect("augment backend received a request within 5s")
            .expect("recording channel open");
        request["messages"][0]["content"]
            .as_str()
            .expect("string content")
            .to_string()
    }

    fn backend_pointing_at(url: String, prompt_file: std::path::PathBuf) -> AugmentBackend {
        AugmentBackend {
            url,
            model: "fast".to_string(),
            prompt_file: prompt_file.to_string_lossy().into_owned(),
            request_prompt_file: String::new(),
            http_client: reqwest::Client::new(),
            memory: Mutex::default(),
            counters: AugmentCounters::default(),
        }
    }

    #[tokio::test]
    async fn task47_prompt_file_change_bumped_by_mtime_is_served_without_restart() {
        let (url, mut rx) = spawn_recording_augment_backend().await;
        let dir = tempfile::tempdir().unwrap();
        let prompt = dir.path().join("backend_prompt_v71a.md");
        write_with_mtime(&prompt, "PROMPT-V1", mtime(1_000));
        let backend = backend_pointing_at(url, prompt.clone());

        backend.get_augmentation("USER-TEXT").await.unwrap();
        assert_eq!(first_message_content(&mut rx).await, "PROMPT-V1\n\nUSER-TEXT");

        write_with_mtime(&prompt, "PROMPT-V2", mtime(2_000));
        backend.get_augmentation("USER-TEXT").await.unwrap();
        assert_eq!(
            first_message_content(&mut rx).await,
            "PROMPT-V2\n\nUSER-TEXT",
            "an explicit mtime bump must be visible without restarting the process"
        );

        backend.get_augmentation("USER-TEXT").await.unwrap();
        assert_eq!(
            first_message_content(&mut rx).await,
            "PROMPT-V2\n\nUSER-TEXT",
            "unchanged mtime serves the cached text"
        );
    }

    #[tokio::test]
    async fn task47_content_change_without_mtime_move_serves_cached_stale_by_design() {
        let (url, mut rx) = spawn_recording_augment_backend().await;
        let dir = tempfile::tempdir().unwrap();
        let prompt = dir.path().join("backend_prompt_v71b.md");
        write_with_mtime(&prompt, "PROMPT-V1", mtime(3_000));
        let backend = backend_pointing_at(url, prompt.clone());

        backend.get_augmentation("USER-TEXT").await.unwrap();
        assert_eq!(first_message_content(&mut rx).await, "PROMPT-V1\n\nUSER-TEXT");

        std::fs::write(&prompt, "PROMPT-V2").unwrap();
        let file = std::fs::OpenOptions::new().write(true).open(&prompt).unwrap();
        file.set_times(std::fs::FileTimes::new().set_modified(mtime(3_000))).unwrap();

        backend.get_augmentation("USER-TEXT").await.unwrap();
        assert_eq!(
            first_message_content(&mut rx).await,
            "PROMPT-V1\n\nUSER-TEXT",
            "cache key is path+mtime: content rewritten under a restored mtime is a \
             documented stale read (the uncached baseline re-read and served V2 here)"
        );
    }

    #[tokio::test]
    async fn task47_missing_prompt_file_keeps_the_empty_prompt_fallback_message_for_message() {
        let (url, mut rx) = spawn_recording_augment_backend().await;
        let missing = std::env::temp_dir().join("task47-no-such-augment-prompt-9f3a.md");
        let backend = backend_pointing_at(url, missing);

        let result = backend.get_augmentation("HI").await;

        assert!(result.is_ok(), "missing prompt file must not fail the request: {result:?}");
        assert_eq!(result.unwrap(), "AUGMENTED");
        assert_eq!(
            first_message_content(&mut rx).await,
            "\n\nHI",
            "the fallback sends an empty backend prompt joined to the user content by \
             two newlines, exactly as the baseline's empty-string fallback did"
        );
    }

    // --- task 48 / F-L7, F-L8: bounded error detail + configurable timeout ---

    #[derive(Clone)]
    struct CaptureWriter(std::sync::Arc<std::sync::Mutex<Vec<u8>>>);

    impl std::io::Write for CaptureWriter {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(buf);
            Ok(buf.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    impl<'a> tracing_subscriber::fmt::MakeWriter<'a> for CaptureWriter {
        type Writer = Self;
        fn make_writer(&self) -> Self::Writer {
            self.clone()
        }
    }

    /// Install a DEBUG-level capture subscriber on THIS thread.
    ///
    /// tracing-core computes each callsite's cached Interest from the current
    /// dispatcher at FIRST hit (rebuild_callsite_interest: get_default under
    /// JustOne, Interest::never when that dispatcher is the NoSubscriber) and
    /// only rebuilds when a GLOBAL subscriber is set - never in this process.
    /// So every test that can first-hit get_augmentation's debug! callsites
    /// must run under a DEBUG-or-better thread subscriber on the SAME thread
    /// (hence flavor = "current_thread" on all of them), or the callsites die
    /// process-wide for all later tests, capture included.
    fn debug_capture_guard() -> (std::sync::Arc<std::sync::Mutex<Vec<u8>>>, tracing::subscriber::DefaultGuard) {
        crate::fixes::pin_interest_cache_for_tests();
        let buf = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let subscriber = tracing_subscriber::fmt()
            .with_ansi(false)
            .with_max_level(tracing::Level::DEBUG)
            .with_writer(CaptureWriter(buf.clone()))
            .finish();
        (buf, tracing::subscriber::set_default(subscriber))
    }

    async fn spawn_status_augment_backend(status: u16, body: &'static str) -> String {
        use tokio::io::AsyncWriteExt;
        use tokio::net::TcpListener;

        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            while let Ok((mut sock, _)) = listener.accept().await {
                tokio::spawn(async move {
                    let response = format!(
                        "HTTP/1.1 {status} ERR\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                        body.len()
                    );
                    let _ = sock.write_all(response.as_bytes()).await;
                    let _ = sock.shutdown().await;
                });
            }
        });
        format!("http://{addr}")
    }

    fn backend_at(url: String) -> AugmentBackend {
        AugmentBackend {
            url,
            model: "fast".to_string(),
            prompt_file: String::new(),
            request_prompt_file: String::new(),
            http_client: reqwest::Client::new(),
            memory: Mutex::default(),
            counters: AugmentCounters::default(),
        }
    }

    #[tokio::test(flavor = "current_thread")]
    async fn task48_error_carries_status_and_first_300_chars_with_truncation_marker() {
        let _capture = debug_capture_guard();
        let body: &'static str = Box::leak(format!("{}{}", "X".repeat(300), "TAILMARK".repeat(50)).into_boxed_str());
        let backend = backend_at(spawn_status_augment_backend(500, body).await);

        let err = backend.get_augmentation("q").await.expect_err("500 must surface an error");

        let text = err.to_string();
        assert!(text.contains("500"), "status must be carried: {text}");
        assert!(text.contains(&"X".repeat(300)), "first 300 chars must be carried");
        assert!(text.contains("..."), "truncation marker must follow the clip");
        assert!(
            !text.contains("TAILMARK"),
            "char 301+ must NOT leak into the error (it is logged at WARN): {text}"
        );
    }

    #[tokio::test(flavor = "current_thread")]
    async fn task48_cjk_error_clip_counts_chars_not_bytes() {
        let _capture = debug_capture_guard();
        let cjk_body: &'static str = Box::leak(format!("{}{}", "中".repeat(300), "禁".repeat(10)).into_boxed_str());
        let backend = backend_at(spawn_status_augment_backend(400, cjk_body).await);

        let err = backend.get_augmentation("q").await.expect_err("400 must surface an error");
        let text = err.to_string();

        assert!(
            text.contains(&"中".repeat(300)),
            "300 CJK chars (900 UTF-8 bytes) must ALL survive the clip - byte-based \
             clipping at 300 would keep only 100"
        );
        assert!(!text.contains("禁"), "char 301+ must not leak: {text}");
    }

    #[tokio::test(flavor = "current_thread")]
    async fn task48_full_error_body_reaches_debug_level_log() {
        let body: &'static str = Box::leak(format!("{}{}", "D".repeat(300), "FULLBODYMARKER-π-🚀").into_boxed_str());
        let backend = backend_at(spawn_status_augment_backend(503, body).await);

        let (buf, _guard) = debug_capture_guard();

        let err = backend.get_augmentation("q").await.expect_err("503 must surface an error");

        let captured = String::from_utf8_lossy(&buf.lock().unwrap().clone()).to_string();
        assert!(
            captured.contains(body),
            "the FULL body (clip tail included) must be visible at debug!; err was: {err}"
        );
    }

    #[tokio::test]
    async fn task48_from_config_honors_timeout_secs_against_stalled_backend() {
        use tokio::net::TcpListener;

        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            let (sock, _) = listener.accept().await.unwrap();
            // The socket must stay OPEN and silent: dropping it would hand reqwest a
            // connection-closed error instantly and the timing assert would prove nothing.
            let _held = sock;
            std::future::pending::<()>().await;
        });

        let config = crate::config::AugmentBackendConfig {
            url: format!("http://{addr}"),
            model: "fast".to_string(),
            prompt_file: String::new(),
            request_prompt_file: String::new(),
            timeout_secs: 1,
            ..Default::default()
        };
        let backend = AugmentBackend::from_config(&config).unwrap();

        let started = std::time::Instant::now();
        let result = backend.get_augmentation("hello").await;
        let elapsed = started.elapsed();

        assert!(result.is_err(), "a stalled backend must surface an error, got {result:?}");
        assert!(
            elapsed < std::time::Duration::from_secs(5),
            "timeout_secs: 1 must abort in ~1s, not the old hard-coded 60s (took {elapsed:?})"
        );
    }
}
