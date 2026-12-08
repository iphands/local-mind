//! Fix for duplicate/malformed filePath in Qwen3-Coder tool calls
//!
//! Handles malformed JSON like:
//! `{"content":"code","filePath":"/path/to/file","filePath"/path/to/file"}`
//!
//! Where:
//! - filePath is duplicated
//! - The second occurrence is malformed JSON (missing colon/value quotes)
//!
//! ## Implementation Strategy (Simplified)
//!
//! Uses **schema-based truncation**: The Write tool schema (Opencode/Claude Code)
//! strictly defines only 2 fields: `content` and `filePath` with no additional
//! properties allowed. Therefore, once we find the first complete `"filePath":"value"`,
//! everything after is garbage by definition.
//!
//! **Fix approach:**
//! 1. Find first `"filePath":"<value>"` occurrence
//! 2. Refuse when the value carries a swallowed-quote signature (a dangling
//!    backslash makes the scan's end a lie — see `swallowed_quote_in_value`)
//! 3. Refuse when a schema-valid `content` entry provably follows the cut
//!    (`json_scan::keys_after`) — deleting it would mean an empty-file Write
//! 4. Truncate after the closing quote of the value, close with `}`
//!
//! This is simpler and more robust than previous multi-stage fallback approaches.
//!
//! ## Schema coupling is by-design config domain
//!
//! The truncation above is only sound because of a fact about the CLIENT's
//! tool configuration, not about models: the Write tool schemas published by
//! Opencode/Claude Code declare exactly two fields — `content` and `filePath`
//! — with `additionalProperties: false`. A schema-valid Write call therefore
//! cannot carry any key after `filePath`, which is what makes "everything after
//! the first complete filePath is garbage" a repair rule rather than a guess.
//!
//! This coupling to the `filePath`-shaped schema is deliberate and is config
//! domain, not a bug to generalize away: an operator whose deployed tool
//! schemas differ (extra fields, a different path key) opts this fix out with
//! `fixes.modules.toolcall_bad_filepath.enabled: false` rather than the fix
//! growing schema-awareness of its own. Triggering is still gated on the
//! structural duplicate/malformed predicates, so a well-formed Write call of
//! ANY shape passes through untouched.

use super::json_scan::{depth1_keys, keys_after, top_level_key_count, top_level_key_spans, KeySpan};
use super::registry::{truncate_snippet, SnippetLimit};
use super::{FixAction, FixError, ResponseFix};
use serde_json::Value;

/// The one non-`filePath` key the Write schema (content + filePath, no
/// additionalProperties) allows after `filePath`: the file body. Deleting a
/// proven instance of it is the damage this fix must never do, so it is the
/// named trigger of the truncation refusal.
const SCHEMA_BODY_KEY: &str = "content";

/// True when the scanned `"value"` token's raw region contains an escaped
/// quote (`\"`) under escape-pair walking. That is the signature of a lone
/// trailing backslash on the model's intended value: the backslash ate the
/// value's closing quote, the scanner ran on to a later key's quote, and the
/// resulting cut point deletes everything it wrongly claimed was one value.
/// A legitimately escaped quote inside a path produces the same signature and
/// is refused too — the fixer cannot delimit it honestly either, and refusing
/// keeps the ORIGINAL bytes instead of guessing.
fn swallowed_quote_in_value(value_raw: &str) -> bool {
    let mut inner = value_raw[1..value_raw.len() - 1].chars();
    while let Some(c) = inner.next() {
        if c != '\\' {
            continue;
        }
        match inner.next() {
            Some('"') | None => return true,
            Some(_) => continue,
        }
    }
    false
}

/// True when some depth-1 key OTHER than `filePath` appears two or more
/// times. `filePath` duplicates are this fix's declared contract (FIRST-wins
/// via spans); every other duplicated key collapses LAST-wins on any JSON
/// consumer's parser — a winner the module neither defines nor may pick, and
/// this fix's byte surgery only speaks to `filePath`. Callers refuse the
/// repair on `true`. Nested duplicates stay out of scope, matching the
/// task-23 depth discipline.
fn has_foreign_duplicate(args: &str) -> bool {
    let Some(keys) = depth1_keys(args) else {
        return false; // not a structurally sound object: no depth-1 key list to inspect
    };
    let mut seen: Vec<&str> = Vec::new();
    keys.iter().map(String::as_str).filter(|k| *k != "filePath").any(|k| {
        if seen.contains(&k) {
            return true;
        }
        seen.push(k);
        false
    })
}

/// serde_json signals its recursion limit as a plain `Syntax` error whose
/// message begins "recursion limit exceeded" (the error class does NOT
/// distinguish it from a genuine parse failure, so the message prefix is the
/// only marker available; pinned at depth 130 by
/// `recursion_limit_error_shape_is_pinned`). A document that trips it is DEEP,
/// not necessarily malformed: from_str stopped at the limit instead of
/// finishing. If a serde_json upgrade changes this message, detection degrades
/// to the pre-T8 behavior (deep-but-valid arguments misclassified, log noise
/// returns) — never to corruption or data loss.
fn is_recursion_limit(e: &serde_json::Error) -> bool {
    e.is_syntax() && e.to_string().starts_with("recursion limit exceeded")
}

/// Fix for malformed filePath in Qwen3-Coder tool calls
///
/// Uses schema-based truncation: Since the Write tool schema only allows
/// `content` and `filePath` fields (no additional properties), we truncate
/// after the first complete `"filePath":"value"` occurrence.
#[derive(Default)]
pub struct ToolcallBadFilepathFix {}

impl ToolcallBadFilepathFix {
    /// Create new fix instance
    pub fn new() -> Self {
        Self {}
    }

    /// Check if arguments are malformed: invalid JSON, or JSON — valid, OR deep
    /// enough that serde's recursion limit stopped the parse — carrying more
    /// than one depth-1 `filePath` key. The count is structural
    /// (`json_scan::top_level_key_count`), so content-embedded `"filePath"`
    /// literals and nested-only keys never register.
    ///
    /// P4-T8 [B8]: a recursion-limit parse failure is NOT a syntax error — the
    /// document is deep, not necessarily broken. Treating it as malformed sent
    /// deep-but-valid tool arguments down the repair path, where truncation
    /// could not rebuild them and the fixer logged a Failed action for a
    /// document that was never malformed. The structural check is limit-free
    /// (serde's streaming walk ignores depth), so the deep arm decides on the
    /// same duplicate predicate as the valid arm.
    fn is_malformed(&self, args: &str) -> bool {
        match serde_json::from_str::<Value>(args) {
            Ok(_) => top_level_key_count(args, "filePath") > 1,
            Err(e) if is_recursion_limit(&e) => top_level_key_count(args, "filePath") > 1,
            Err(_) => true, // a genuine syntax error
        }
    }

    /// Check if a string is valid JSON
    fn is_valid_json(&self, s: &str) -> bool {
        serde_json::from_str::<Value>(s).is_ok()
    }

    /// Attempt to fix malformed arguments string using schema-based truncation
    /// Key insight: Write tool schema has only 2 fields (content, filePath) with no
    /// additional properties allowed. Once we find the first complete "filePath":"value",
    /// everything after is garbage by definition — PROVED garbage, that is: two
    /// refusal rules gate the cut (see `swallowed_quote_in_value` and the
    /// `keys_after` guard below), because on those shapes "everything after"
    /// is not provably garbage and truncating would destroy client data.
    ///
    /// `Ok` guarantees valid JSON. `Err` means the arguments are unparseable and
    /// no schema surgery can rebuild them — the old `"{}"` fallback destroyed the
    /// whole payload here and was reported as Fixed (B-H1); the fixer now reports
    /// the failure so callers keep the ORIGINAL arguments.
    fn fix_arguments(&self, args: &str) -> Result<String, FixError> {
        // Valid JSON? Resolve duplicate depth-1 `filePath` keys FIRST-wins
        // ([B-M2]) by BYTE SURGERY, not a serde round-trip. P4-T7 [B7]: the old
        // path re-serialized the whole document through `Value` (no
        // arbitrary_precision), corrupting big integers and high-precision
        // decimals in NON-duplicate fields — and the winner value itself, whose
        // parse-then-reserialize lost precision too. Deleting each later
        // duplicate span's `preceding-comma..value.end` from the RAW string
        // keeps every surviving byte verbatim. The is_malformed gate guarantees
        // a duplicate exists on this branch, so the surgery is the normal path;
        // the no-duplicate arm is a defensive verbatim return.
        if serde_json::from_str::<Value>(args).is_ok() {
            let spans = top_level_key_spans(args, "filePath");
            let Some((_, later)) = spans.split_first() else {
                // not a depth-1 object carrying filePath at all: verbatim.
                return Ok(args.to_string());
            };
            if later.is_empty() {
                // no duplicate filePath: verbatim. The is_malformed gate makes
                // this unreachable, but the byte-preservation contract is
                // absolute - never re-serialize a document this fix did not change.
                return Ok(args.to_string());
            }
            return match Self::cut_later_duplicates(args, later) {
                Some(rebuilt) if self.is_valid_json(&rebuilt) => Ok(rebuilt),
                Some(rebuilt) => Err(FixError::Rebuild(format!(
                    "byte surgery on duplicate filePath produced invalid JSON: {}",
                    truncate_snippet(&rebuilt, 200, SnippetLimit::Chars)
                ))),
                None => Err(FixError::Rebuild(format!(
                    "duplicate filePath spans carry no provable preceding comma - the cut is unknowable: {}",
                    truncate_snippet(args, 200, SnippetLimit::Chars)
                ))),
            };
        }

        // Invalid JSON - apply schema-based truncation
        // Find first "filePath":"value", truncate after, close with }
        let filepath_key = r#""filePath":"#;
        let Some(start) = args.find(filepath_key) else {
            return Err(FixError::Parse(format!(
                "unparseable arguments carry no repairable \"filePath\":\"<value>\" pattern: {}",
                truncate_snippet(args, 200, SnippetLimit::Chars)
            )));
        };
        let after_colon = &args[start + filepath_key.len()..];

        // Find the end of the string value (handles escapes correctly)
        let Some(value_end) = self.find_string_end(after_colon) else {
            return Err(FixError::Parse(format!(
                "first filePath value has no closing quote: {}",
                truncate_snippet(args, 200, SnippetLimit::Chars)
            )));
        };
        // A lone trailing backslash on the model's intended value swallows the
        // value's own closing quote, so the scan above stopped on some LATER
        // key's quote: the path comes out mangled and everything up to that
        // quote gets deleted. The cut point is a lie — refuse.
        if swallowed_quote_in_value(&after_colon[..value_end]) {
            return Err(FixError::Parse(format!(
                "first filePath value carries a swallowed quote (dangling backslash before a closing quote) - the value boundary is unknowable: {}",
                truncate_snippet(args, 200, SnippetLimit::Chars)
            )));
        }
        let end_pos = start + filepath_key.len() + value_end;

        // Truncation is only sound when everything after the first complete
        // filePath is garbage. Schema-wise the one key that may legally follow
        // is `content` (the Write body), and deleting a PROVEN `content` entry
        // turns the call into an empty-file Write. keys_after proves each
        // entry it can walk; a `content` among them (or anywhere the walk can
        // reach) refuses the cut. Past the first structural break nothing is
        // provable and truncation proceeds, which is the fix's declared
        // domain: only provable garbage gets deleted beyond a provable cut.
        if keys_after(args, end_pos).iter().any(|key| key == SCHEMA_BODY_KEY) {
            return Err(FixError::Rebuild(format!(
                "a schema-valid \"{SCHEMA_BODY_KEY}\" entry follows the first filePath value - truncating there would delete the file body: {}",
                truncate_snippet(args, 200, SnippetLimit::Chars)
            )));
        }
        let mut result = args[..end_pos].to_string();

        result.push('}');

        if self.is_valid_json(&result) {
            return Ok(result);
        }
        Err(FixError::Rebuild(format!(
            "schema-truncation candidate is still invalid JSON: {}",
            truncate_snippet(&result, 200, SnippetLimit::Chars)
        )))
    }

    /// P4-T7 [B7]: the byte surgery behind FIRST-wins ([B-M2]). Deletes every
    /// depth-1 `filePath` span after the first from the RAW `args`, cutting each
    /// one's `preceding-comma..value.end` — the operation json_scan's span API
    /// exists for (its test module proves the exposed offsets are sufficient).
    /// No serde round-trip: every surviving byte — big integers, high-precision
    /// decimals, formatting, and the winner's own value — is verbatim.
    ///
    /// `later` is the ordered spans after the first (from
    /// `top_level_key_spans(args, "filePath")`). Returns `None` when a later
    /// span has no provable preceding comma, so the caller fail-safes with
    /// `Err(Rebuild)` rather than guessing at a cut point.
    fn cut_later_duplicates(args: &str, later: &[KeySpan]) -> Option<String> {
        let b = args.as_bytes();
        let mut out = String::with_capacity(args.len());
        let mut prev = 0usize;
        for sp in later {
            // Walk back over whitespace to the comma preceding this entry.
            let mut s = sp.key.start;
            while s > 0 && matches!(b[s - 1], b' ' | b'\t' | b'\n' | b'\r') {
                s -= 1;
            }
            if s == 0 || b[s - 1] != b',' {
                return None; // no provable comma: the cut is unknowable
            }
            let cut_start = s - 1;
            let cut_end = sp.value.end;
            if cut_start < prev {
                return None; // defensive: cuts must be ordered and non-overlapping
            }
            out.push_str(&args[prev..cut_start]);
            prev = cut_end;
        }
        out.push_str(&args[prev..]);
        Some(out)
    }

    /// Find the end of a JSON string value starting from position after colon.
    /// Returns a **byte offset** (not a char count) so callers can safely slice `&str`.
    fn find_string_end(&self, s: &str) -> Option<usize> {
        let mut iter = s.char_indices().peekable();

        // Skip whitespace and colon
        while let Some(&(_, c)) = iter.peek() {
            if c.is_whitespace() || c == ':' {
                iter.next();
            } else {
                break;
            }
        }

        // Expect opening quote
        match iter.next() {
            Some((_, '"')) => {}
            _ => return None,
        }

        // Find closing quote (handle escapes), return byte position after it
        while let Some((pos, c)) = iter.next() {
            if c == '\\' {
                iter.next(); // skip the escaped character
                continue;
            }
            if c == '"' {
                return Some(pos + '"'.len_utf8());
            }
        }

        None
    }

    /// Buffered repair, Result-typed: aborts with `Err` on the first malformed
    /// call whose arguments cannot be rebuilt. A caller that receives `Err`
    /// must DISCARD the returned-by-value response entirely (it may be
    /// partially repaired) — which is why [`Self::apply`] keeps an original.
    ///
    /// [`Self::apply`]: ToolcallBadFilepathFix::apply
    fn apply_checked(&self, mut response: Value) -> Result<(Value, FixAction), FixError> {
        let mut repairs: Vec<FixAction> = Vec::new();

        if let Some(choices) = response.get_mut("choices").and_then(|c| c.as_array_mut()) {
            for choice in choices {
                if let Some(tool_calls) = choice
                    .get_mut("message")
                    .and_then(|m| m.get_mut("tool_calls"))
                    .and_then(|tc| tc.as_array_mut())
                {
                    for call in tool_calls {
                        if let Some(function) = call.get_mut("function") {
                            if let Some(args) = function.get("arguments").and_then(|a| a.as_str()) {
                                if self.is_malformed(args) {
                                    // Root rule: FIRST-wins is defined for
                                    // filePath only. A duplicated ANY OTHER
                                    // depth-1 key would collapse LAST-wins on
                                    // the consumer's JSON parser, so the whole
                                    // repair is refused for this call — skipped
                                    // without an action, WARN for the operator.
                                    // No guessing.
                                    if has_foreign_duplicate(args) {
                                        tracing::warn!(
                                            fix_name = self.name(),
                                            arguments = %truncate_snippet(args, 200, SnippetLimit::Chars),
                                            "Duplicated non-filePath key - refusing repair (FIRST-wins is only defined for filePath)"
                                        );
                                        continue;
                                    }
                                    let original = args.to_string();
                                    let fixed = self.fix_arguments(args)?;
                                    function["arguments"] = Value::String(fixed.clone());
                                    repairs.push(FixAction::fixed(&original, &fixed));
                                }
                            }
                        }
                    }
                }
            }
        }
        Ok((response, FixAction::aggregate_repairs(&repairs)))
    }
}

impl ResponseFix for ToolcallBadFilepathFix {
    fn name(&self) -> &str {
        "toolcall_bad_filepath"
    }

    fn description(&self) -> &str {
        "Fixes duplicate/malformed filePath in Qwen3-Coder tool calls"
    }

    fn applies(&self, response: &Value) -> bool {
        // Check for tool_calls with potentially malformed arguments
        response
            .get("choices")
            .and_then(|c| c.as_array())
            .map(|choices| {
                choices.iter().any(|choice| {
                    choice
                        .get("message")
                        .and_then(|m| m.get("tool_calls"))
                        .and_then(|tc| tc.as_array())
                        .map(|calls| {
                            calls.iter().any(|call| {
                                call.get("function")
                                    .and_then(|f| f.get("arguments"))
                                    .and_then(|a| a.as_str())
                                    .map(|args| self.is_malformed(args))
                                    .unwrap_or(false)
                            })
                        })
                        .unwrap_or(false)
                })
            })
            .unwrap_or(false)
    }

    fn apply(&self, response: Value) -> (Value, FixAction) {
        // Fail-safe mirror of apply_checked: FixError carries no response, so
        // an original is kept to return when the fixer reports irreparable
        // content. Callers therefore receive the ORIGINAL or a fully-fixed
        // response — never partial repairs, never the destructive "{}".
        // The clone is the fail-safe (task-31 precedent); apply() only runs
        // once applies() matched.
        let original = response.clone();
        match self.apply_checked(response) {
            Ok(outcome) => outcome,
            Err(error) => {
                let snippet = truncate_snippet(&original.to_string(), 200, SnippetLimit::Chars);
                (original, FixAction::failed(&snippet, &error.to_string()))
            }
        }
    }

    /// Report the fixer's structural failure as `Err` so the registry records
    /// a `FixAction::Failed` and forwards the ORIGINAL response untouched
    /// (task-31 fail-safe interface). [`Self::apply`] stays the infallible
    /// mirror for the context-free path.
    ///
    /// [`Self::apply`]: ResponseFix::apply
    fn apply_with_context(&self, response: Value, _request: &Value) -> Result<(Value, FixAction), FixError> {
        self.apply_checked(response)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fix_duplicate_filepath() {
        let fix = ToolcallBadFilepathFix::new();

        let malformed = r#"{"content":"code","filePath":"/path/to/file","filePath"/path/to/file"}"#;
        assert!(fix.is_malformed(malformed));

        let fixed = fix.fix_arguments(malformed).expect("truncation must repair");
        assert!(fix.is_valid_json(&fixed));
    }

    #[test]
    fn test_valid_json_passthrough() {
        let fix = ToolcallBadFilepathFix::new();

        let valid = r#"{"content":"code","filePath":"/path/to/file"}"#;
        assert!(!fix.is_malformed(valid));

        let fixed = fix.fix_arguments(valid).expect("valid JSON round-trips");
        assert_eq!(fixed, valid);
    }

    #[test]
    fn test_is_valid_json() {
        let fix = ToolcallBadFilepathFix::new();

        assert!(fix.is_valid_json("{}"));
        assert!(fix.is_valid_json("{\"key\": \"value\"}"));
        assert!(fix.is_valid_json("[]"));
        assert!(!fix.is_valid_json("invalid"));
        assert!(!fix.is_valid_json("{broken"));
    }

    #[test]
    fn test_is_malformed() {
        let fix = ToolcallBadFilepathFix::new();

        // Valid JSON with filePath - not malformed
        assert!(!fix.is_malformed(r#"{"filePath": "/path"}"#));

        // Invalid JSON with filePath - malformed
        assert!(fix.is_malformed(r#"{"filePath": "/path" broken"#));

        // Valid JSON without filePath - not malformed (no filePath to check)
        assert!(!fix.is_malformed(r#"{"other": "value"}"#));
    }

    #[test]
    fn test_fix_arguments_empty() {
        let fix = ToolcallBadFilepathFix::new();

        let empty = "{}";
        let fixed = fix.fix_arguments(empty).expect("valid JSON round-trips");
        assert_eq!(fixed, "{}");
    }

    #[test]
    fn test_fix_arguments_non_ascii_filepath() {
        let fix = ToolcallBadFilepathFix::new();

        // Non-ASCII path — previously would panic due to char/byte index mismatch
        let malformed = r#"{"filePath":"/日本語/file.txt","extra":"dropped","filePath":"/日本語/file.txt"}"#;
        let fixed = fix.fix_arguments(malformed).expect("dup keys round-trip");
        assert!(
            fix.is_valid_json(&fixed),
            "fix_arguments panicked or produced invalid JSON for non-ASCII path: {fixed}"
        );

        // German umlaut path
        let malformed2 = r#"{"filePath":"/über/lösung.rs","x":1,"filePath":"/über/lösung.rs"}"#;
        let fixed2 = fix.fix_arguments(malformed2).expect("dup keys round-trip");
        assert!(
            fix.is_valid_json(&fixed2),
            "fix_arguments panicked or produced invalid JSON for umlaut path: {fixed2}"
        );
    }

    #[test]
    fn test_fix_arguments_complex_valid() {
        let fix = ToolcallBadFilepathFix::new();

        let valid = r#"{"content":"some code","filePath":"/home/user/file.txt"}"#;
        let fixed = fix.fix_arguments(valid).expect("valid JSON round-trips");
        // Should return valid JSON (might be reformatted)
        assert!(fix.is_valid_json(&fixed));
    }

    #[test]
    fn test_applies_no_choices() {
        let fix = ToolcallBadFilepathFix::new();

        let response = serde_json::json!({"other": "data"});
        assert!(!fix.applies(&response));
    }

    #[test]
    fn test_applies_no_tool_calls() {
        let fix = ToolcallBadFilepathFix::new();

        let response = serde_json::json!({
            "choices": [{
                "message": {"content": "Hello"}
            }]
        });
        assert!(!fix.applies(&response));
    }

    #[test]
    fn test_applies_valid_tool_call() {
        let fix = ToolcallBadFilepathFix::new();

        let response = serde_json::json!({
            "choices": [{
                "message": {
                    "tool_calls": [{
                        "function": {
                            "name": "write",
                            "arguments": "{\"content\":\"code\",\"filePath\":\"/path\"}"
                        }
                    }]
                }
            }]
        });
        // Valid JSON - doesn't apply
        assert!(!fix.applies(&response));
    }

    #[test]
    fn test_applies_malformed_tool_call() {
        let fix = ToolcallBadFilepathFix::new();

        let response = serde_json::json!({
            "choices": [{
                "message": {
                    "tool_calls": [{
                        "function": {
                            "name": "write",
                            "arguments": "{\"filePath\":\"/path\",\"filePath\"/broken\"}"
                        }
                    }]
                }
            }]
        });
        assert!(fix.applies(&response));
    }

    #[test]
    fn test_apply_no_changes_needed() {
        let fix = ToolcallBadFilepathFix::new();

        let response = serde_json::json!({
            "choices": [{
                "message": {
                    "content": "Hello",
                    "tool_calls": null
                }
            }]
        });

        let (result, action) = fix.apply(response.clone());
        assert_eq!(result, response);
        assert!(!action.detected());
    }

    #[test]
    fn test_apply_fixes_malformed() {
        let fix = ToolcallBadFilepathFix::new();

        let response = serde_json::json!({
            "choices": [{
                "message": {
                    "tool_calls": [{
                        "function": {
                            "name": "write",
                            "arguments": "{\"content\":\"code\",\"filePath\":\"/path\",\"filePath\"/broken\"}"
                        }
                    }]
                }
            }]
        });

        let (result, action) = fix.apply(response);
        let args = result["choices"][0]["message"]["tool_calls"][0]["function"]["arguments"]
            .as_str()
            .unwrap();
        assert!(fix.is_valid_json(args));
        assert!(action.detected());
    }

    #[test]
    fn test_fix_malformed_json_no_filepath() {
        let fix = ToolcallBadFilepathFix::new();

        // Malformed JSON and no filePath. Task 24 (B-H4): ANY unparseable
        // arguments are malformed — detection is `from_str::<Value>(args).is_err()
        // || top_level_key_count(...) > 1` and no longer requires an intact
        // `"filePath"` substring (the old heuristic's false negative let a broken
        // key like `{"filePath: ...` slip through unfixed). The original comment
        // of this test already stated the desired behavior ("should still try to
        // fix"); its old assertion pinned the substring heuristic, not the intent.
        let malformed = r#"{"key": "value" broken"#;
        assert!(fix.is_malformed(malformed), "invalid JSON is malformed");

        // Task 22 (B-H1): the OLD shape of this test asserted a valid-JSON
        // return, pinning the "{}" fallback that destroyed the payload while
        // apply() reported it as Fixed. The behavior the test's comment always
        // demanded ("still try to fix") now means: repair it or report Err —
        // never fabricate content.
        let outcome = fix.fix_arguments(malformed);
        assert!(
            matches!(outcome, Err(FixError::Parse(_))),
            "unparseable arguments without a repair pattern must Err, got: {outcome:?}"
        );
    }

    #[test]
    fn test_fix_keep_duplicate_mode() {
        let fix = ToolcallBadFilepathFix::new();
        let malformed = r#"{"filePath":"/path","filePath"/broken"}"#;
        let fixed = fix
            .fix_arguments(malformed)
            .expect("first filePath is intact, truncation must repair");
        assert!(fix.is_valid_json(&fixed), "Fixed output should be valid JSON");
    }

    #[test]
    fn test_multiple_tool_calls() {
        let fix = ToolcallBadFilepathFix::new();

        let response = serde_json::json!({
            "choices": [{
                "message": {
                    "tool_calls": [
                        {
                            "function": {
                                "name": "read",
                                "arguments": "{\"filePath\":\"/valid/path\"}"
                            }
                        },
                        {
                            "function": {
                                "name": "write",
                                "arguments": "{\"filePath\":\"/path\",\"filePath\"/broken\"}"
                            }
                        }
                    ]
                }
            }]
        });

        assert!(fix.applies(&response));
        let (result, action) = fix.apply(response);

        // First tool call should be unchanged
        let args1 = result["choices"][0]["message"]["tool_calls"][0]["function"]["arguments"]
            .as_str()
            .unwrap();
        assert!(fix.is_valid_json(args1));

        // Second tool call should be fixed
        let args2 = result["choices"][0]["message"]["tool_calls"][1]["function"]["arguments"]
            .as_str()
            .unwrap();
        assert!(fix.is_valid_json(args2));
        assert!(action.detected());
    }

    #[test]
    fn test_escaped_characters() {
        let fix = ToolcallBadFilepathFix::new();

        let valid = r#"{"content":"line1\nline2","filePath":"/path/to/file"}"#;
        assert!(!fix.is_malformed(valid));

        let fixed = fix.fix_arguments(valid).expect("valid JSON round-trips");
        assert!(fix.is_valid_json(&fixed));
    }

    // ============================================================
    // BIG-FIX F12-R1 (MAJOR 1-3): truncation must REFUSE, not destroy
    // The three review repro shapes (raws in
    // .omo/evidence/big-fix/f12-fix-r1.txt) each silently deleted or
    // rewrote client data on the pre-fix baseline.
    // ============================================================

    #[test]
    fn f12r1_major1_proven_content_after_first_filepath_refuses() {
        let fix = ToolcallBadFilepathFix::new();
        let args = r#"{"filePath":"/tmp/x.txt","content":"THE ENTIRE FILE BODY","filePath"/tmp/x.txt"}"#;
        assert!(fix.is_malformed(args));

        let outcome = fix.fix_arguments(args);
        assert!(
            matches!(outcome, Err(FixError::Rebuild(_))),
            "a provable `content` entry after the cut must refuse truncation, got {outcome:?}"
        );

        let response = fuzz_response(Some(args));
        let (result, action) = fix.apply(response);
        let args_out = result["choices"][0]["message"]["tool_calls"][0]["function"]["arguments"]
            .as_str()
            .expect("arguments stay a string");
        assert_eq!(args_out, args, "refusal must forward the ORIGINAL bytes");
        assert!(matches!(action, FixAction::Failed { .. }), "refusal must report Failed");
    }

    #[test]
    fn f12r1_major1_content_first_dup_still_repairs() {
        // Control for the refusal above: the declared shape (body BEFORE
        // filePath) still repairs — the keys_after walk from the cut finds
        // only the broken filePath entry, never `content`.
        let fix = ToolcallBadFilepathFix::new();
        let args = r#"{"content":"BODY","filePath":"/x","filePath"/bad"}"#;
        let fixed = fix.fix_arguments(args).expect("content-first shape must repair");
        let parsed: Value = serde_json::from_str(&fixed).expect("valid JSON");
        assert_eq!(parsed["content"], "BODY");
        assert_eq!(parsed["filePath"], "/x");
    }

    #[test]
    fn f12r1_major2_swallowed_quote_refuses() {
        let fix = ToolcallBadFilepathFix::new();
        let args = r#"{"filePath":"/p\","content":"BODY"}"#;
        assert!(fix.is_malformed(args));

        let outcome = fix.fix_arguments(args);
        assert!(
            matches!(outcome, Err(FixError::Parse(_))),
            "a swallowed quote makes the cut point a lie — must refuse, got {outcome:?}"
        );

        let response = fuzz_response(Some(args));
        let (result, _action) = fix.apply(response);
        let args_out = result["choices"][0]["message"]["tool_calls"][0]["function"]["arguments"]
            .as_str()
            .expect("arguments stay a string");
        assert_eq!(args_out, args, "original bytes must survive the refusal");
    }

    #[test]
    fn f12r1_major2_even_backslash_control_repairs() {
        // Legit trailing backslash (EVEN escape pair): the scan ends honestly,
        // truncation repairs as declared.
        let fix = ToolcallBadFilepathFix::new();
        let args = r#"{"filePath":"/p\\","filePath"/x"}"#;
        let fixed = fix.fix_arguments(args).expect("even-backslash shape must repair");
        let parsed: Value = serde_json::from_str(&fixed).expect("valid JSON");
        assert_eq!(parsed["filePath"].as_str(), Some("/p\\"), "winner is one trailing backslash");
    }

    #[test]
    fn f12r1_major3_foreign_duplicate_key_refused_untouched() {
        let fix = ToolcallBadFilepathFix::new();
        let args = r#"{"filePath":"/first","filePath":"/second","content":"GOOD BODY","content":"BAD BODY"}"#;
        assert!(fix.is_malformed(args));

        let response = fuzz_response(Some(args));
        let (result, action) = fix.apply(response.clone());
        assert_eq!(result, response, "refused repair must not touch the response");
        assert!(!action.detected(), "skipped repair reports no fix action");
    }

    #[test]
    fn test_user_reported_malformed_pattern() {
        // This tests the exact pattern reported by the user:
        // {"content":"...","filePath":"/path","filePath"/path"}
        // Where the second filePath is missing the colon
        let fix = ToolcallBadFilepathFix::new();

        let malformed = r#"{"content":"some code","filePath":"/home/user/file.c","filePath"/home/user/file.c"}"#;

        // Verify it's detected as malformed
        assert!(fix.is_malformed(malformed), "Should detect malformed pattern");

        // Verify the fix produces valid JSON
        let fixed = fix.fix_arguments(malformed).expect("truncation must repair");
        assert!(fix.is_valid_json(&fixed), "Fixed output should be valid JSON, got: {}", fixed);

        // Verify the fixed output contains the expected content
        let parsed: serde_json::Value = serde_json::from_str(&fixed).unwrap();
        assert_eq!(parsed["content"], "some code");
        assert_eq!(parsed["filePath"], "/home/user/file.c");
    }

    // ============================================================
    // PHASE 1: Test-First Fix - Tests from the Plan
    // ============================================================

    #[test]
    fn test_user_exact_error_pattern_non_streaming() {
        let fix = ToolcallBadFilepathFix::new();

        // EXACT pattern from user's error
        let malformed = "{\"content\":\"#!/usr/bin/perl\\n# test\\n\",\"filePath\":\"/home/iphands/prog/slop/trash/primes.pl\",\"filePath\"/home/iphands/prog/slop/llama-proxy/trash/primes.pl\"}";

        println!("Testing malformed: {}", malformed);

        // Step 1: Verify it's detected as malformed
        assert!(fix.is_malformed(malformed), "Should detect as malformed");

        // Step 2: Apply the fix
        let fixed = fix.fix_arguments(malformed).expect("truncation must repair");
        println!("Fixed result: {}", fixed);

        // Step 3: Verify the fixed version is valid JSON
        assert!(fix.is_valid_json(&fixed), "Fixed version MUST be valid JSON, got: {}", fixed);

        // Step 4: Parse and verify structure
        let parsed: serde_json::Value = serde_json::from_str(&fixed).expect("Should parse as JSON");
        assert!(parsed.get("content").is_some(), "Should have content field");
        assert!(parsed.get("filePath").is_some(), "Should have filePath field");

        // Step 5: Verify we kept the FIRST filePath value
        let filepath = parsed["filePath"].as_str().unwrap();
        assert_eq!(
            filepath, "/home/iphands/prog/slop/trash/primes.pl",
            "Should keep first filePath value, got: {}",
            filepath
        );
    }

    #[test]
    fn test_user_pattern_in_full_response() {
        let fix = ToolcallBadFilepathFix::new();

        // Full non-streaming response with user's exact error
        let response = serde_json::json!({
            "id": "chatcmpl-123",
            "object": "chat.completion",
            "created": 1234567890,
            "model": "qwen3-coder",
            "choices": [{
                "index": 0,
                "message": {
                    "role": "assistant",
                    "content": null,
                    "tool_calls": [{
                        "id": "call_1",
                        "type": "function",
                        "function": {
                            "name": "write",
                            "arguments": "{\"content\":\"#!/usr/bin/perl\\n# test\\n\",\"filePath\":\"/home/iphands/prog/slop/trash/primes.pl\",\"filePath\"/home/iphands/prog/slop/llama-proxy/trash/primes.pl\"}"
                        }
                    }]
                },
                "finish_reason": "tool_calls"
            }],
            "usage": {
                "prompt_tokens": 100,
                "completion_tokens": 50,
                "total_tokens": 150
            }
        });

        println!("Testing full response with malformed tool call");

        // Verify the fix applies
        assert!(fix.applies(&response), "Fix should apply to this response");

        // Apply the fix
        let (fixed_response, action) = fix.apply(response);

        // Verify fix was applied
        assert!(action.detected(), "Should detect and fix the malformed content");

        // Extract the fixed arguments
        let fixed_args = fixed_response["choices"][0]["message"]["tool_calls"][0]["function"]["arguments"]
            .as_str()
            .unwrap();

        println!("Fixed arguments: {}", fixed_args);

        // CRITICAL: Verify the fixed arguments are valid JSON
        let parsed_result = serde_json::from_str::<serde_json::Value>(fixed_args);
        assert!(
            parsed_result.is_ok(),
            "Fixed arguments MUST be valid JSON! Parse error: {:?}\nArguments: {}",
            parsed_result.err(),
            fixed_args
        );

        // Verify structure
        let parsed = parsed_result.unwrap();
        assert!(parsed.get("content").is_some());
        assert!(parsed.get("filePath").is_some());
        assert_eq!(parsed["filePath"], "/home/iphands/prog/slop/trash/primes.pl");
    }

    #[test]
    fn test_simpler_malformed_patterns() {
        let fix = ToolcallBadFilepathFix::new();

        // Test various malformed patterns
        let test_cases = vec![
            // Original simple case
            (r#"{"filePath":"/path1","filePath"/path2"}"#, "simple missing colon"),
            // With content field
            (r#"{"content":"code","filePath":"/path1","filePath"/path2"}"#, "with content"),
            // Duplicate with colon (both valid keys)
            (r#"{"filePath":"/path1","filePath":"/path2"}"#, "duplicate valid keys"),
        ];

        for (malformed, description) in test_cases {
            println!("\nTesting case: {}", description);
            println!("Input: {}", malformed);

            assert!(
                fix.is_malformed(malformed),
                "Case '{}' should be detected as malformed",
                description
            );

            let fixed = fix.fix_arguments(malformed).expect("truncation must repair");
            println!("Fixed: {}", fixed);

            assert!(
                fix.is_valid_json(&fixed),
                "Case '{}' should produce valid JSON after fix, got: {}",
                description,
                fixed
            );
        }
    }

    #[test]
    fn test_new_pattern_brace_after_filepath() {
        let fix = ToolcallBadFilepathFix::new();

        // Test "filePath} pattern (key followed by } instead of proper value)
        let malformed = r#"{"content":"code","filePath":"/path1","filePath}/path2"}"#;
        assert!(fix.is_malformed(malformed), "Should detect 'filePath}}' as malformed");

        let fixed = fix.fix_arguments(malformed).expect("truncation must repair");
        assert!(
            fix.is_valid_json(&fixed),
            "Fixed version should be valid JSON, got: {}",
            fixed
        );
    }

    #[test]
    fn test_new_pattern_slash_after_filepath() {
        let fix = ToolcallBadFilepathFix::new();

        // Test "filePath/ pattern (key followed by / without colon)
        let malformed = r#"{"content":"code","filePath":"/path1","filePath/path2"}"#;
        assert!(fix.is_malformed(malformed), "Should detect 'filePath/' as malformed");

        let fixed = fix.fix_arguments(malformed).expect("truncation must repair");
        // Note: The aggressive fix may not always produce valid JSON for all patterns,
        // but we should at least not crash
        println!("Fixed output: {}", fixed);
    }

    #[test]
    fn test_log_level_is_default_info() {
        use crate::fixes::{FixLogLevel, ResponseFix};
        let fix = ToolcallBadFilepathFix::new();

        // Verify this fix uses the default INFO log level
        assert_eq!(fix.log_level(), FixLogLevel::Info);
    }

    // ---- Multibyte regression tests for the buffered `apply()` path ----
    //
    // These pin the fix's OWN char-safety on the schema-based truncation path
    // (`fix_arguments` -> `find_string_end` -> `&args[..end_pos]` byte slicing).
    // The task-2 stats truncator is irrelevant here: a panic or a wrong slice in
    // this module would fail these tests independently of that code.
    //
    // Every payload below is INVALID JSON whose SECOND `filePath` key is malformed
    // (missing colon/quotes), which is what routes `fix_arguments` through the
    // truncation path rather than the valid-JSON surgery branch. `content` is placed
    // BEFORE `filePath` so the truncation preserves it, proving first-wins + content-kept.

    #[test]
    fn test_apply_buffered_cjk_multibyte_first_wins() {
        // Given a buffered response whose tool-call arguments hold CJK content and a
        // CJK filePath followed by a malformed duplicate filePath.
        let fix = ToolcallBadFilepathFix::new();
        let args = r#"{"content":"中文测试内容","filePath":"/x/中文测试目录/file.rs","filePath"/x/第二个坏路径"}"#;
        let response = serde_json::json!({
            "choices": [{
                "finish_reason": "tool_calls",
                "message": {
                    "tool_calls": [{
                        "index": 0,
                        "function": { "name": "write", "arguments": args }
                    }]
                }
            }]
        });
        assert!(fix.applies(&response), "CJK payload must be detected as malformed");

        // When the buffered fix runs. (A panic here fails the test = no-panic proof.)
        let (result, action) = fix.apply(response);

        // Then the rebuilt arguments are valid JSON, first-wins, and content survives.
        let args_out = result["choices"][0]["message"]["tool_calls"][0]["function"]["arguments"]
            .as_str()
            .expect("arguments must remain a string");
        assert!(fix.is_valid_json(args_out), "CJK fix produced invalid JSON: {args_out}");
        let parsed: Value = serde_json::from_str(args_out).expect("fixed args must parse");
        assert_eq!(
            parsed["filePath"].as_str(),
            Some("/x/中文测试目录/file.rs"),
            "first (multibyte) filePath must win"
        );
        assert_eq!(
            parsed["content"].as_str(),
            Some("中文测试内容"),
            "multibyte content before filePath must be preserved"
        );
        assert!(matches!(action, FixAction::Fixed { .. }), "action must be Fixed");
    }

    #[test]
    fn test_apply_buffered_emoji_4byte_multibyte() {
        // Given arguments whose content and winning filePath contain 4-byte UTF-8 emoji.
        let fix = ToolcallBadFilepathFix::new();
        let args = r#"{"content":"写入🀄内容🎉","filePath":"/x/🀄目录/文件.rs","filePath"/x/坏🎉"}"#;
        let response = serde_json::json!({
            "choices": [{
                "message": {
                    "tool_calls": [{
                        "index": 0,
                        "function": { "name": "write", "arguments": args }
                    }]
                }
            }]
        });
        assert!(fix.applies(&response));

        // When (panic on a 4-byte char boundary would fail here).
        let (result, action) = fix.apply(response);

        // Then valid JSON, first-wins, emoji content preserved.
        let args_out = result["choices"][0]["message"]["tool_calls"][0]["function"]["arguments"]
            .as_str()
            .expect("arguments must remain a string");
        assert!(fix.is_valid_json(args_out), "emoji fix produced invalid JSON: {args_out}");
        let parsed: Value = serde_json::from_str(args_out).expect("fixed args must parse");
        assert_eq!(parsed["filePath"].as_str(), Some("/x/🀄目录/文件.rs"));
        assert_eq!(parsed["content"].as_str(), Some("写入🀄内容🎉"));
        assert!(matches!(action, FixAction::Fixed { .. }));
    }

    #[test]
    fn test_apply_buffered_escaped_unicode_probe() {
        // Given arguments whose winning filePath carries \uXXXX escapes (raw backslash-u
        // inside the arguments string) followed by a malformed duplicate filePath.
        // \u4e2d\u6587\u4ef6 decodes to 中文件.
        let fix = ToolcallBadFilepathFix::new();
        let args = r#"{"content":"esc content","filePath":"/x/\u4e2d\u6587\u4ef6/file.rs","filePath"/x/bad"}"#;
        let response = serde_json::json!({
            "choices": [{
                "message": {
                    "tool_calls": [{
                        "index": 0,
                        "function": { "name": "write", "arguments": args }
                    }]
                }
            }]
        });
        assert!(fix.applies(&response));

        // When.
        let (result, action) = fix.apply(response);

        // Then the truncation kept the escape-sequence value intact and serde decodes it.
        let args_out = result["choices"][0]["message"]["tool_calls"][0]["function"]["arguments"]
            .as_str()
            .expect("arguments must remain a string");
        assert!(
            fix.is_valid_json(args_out),
            "escaped-unicode fix produced invalid JSON: {args_out}"
        );
        let parsed: Value = serde_json::from_str(args_out).expect("fixed args must parse");
        assert_eq!(
            parsed["filePath"].as_str(),
            Some("/x/中文件/file.rs"),
            r"\uXXXX escapes must survive truncation and decode"
        );
        assert_eq!(parsed["content"].as_str(), Some("esc content"));
        assert!(matches!(action, FixAction::Fixed { .. }));
    }

    // ============================================================
    // TASK 24 (B-M1, B-H4): structural detection via json_scan
    // ============================================================
    // is_malformed must be exactly: invalid JSON OR more than one depth-1
    // `filePath` key. Content-embedded `"filePath"` literals, nested-only keys,
    // and escaped-quote decoys must NOT trigger; real duplicates (valid or
    // malformed) and any unparseable payload MUST trigger.

    #[test]
    fn test_content_embedded_filepath_literal_not_malformed() {
        // Given valid JSON whose content value carries a literal `{"filePath":`
        // decoy plus exactly one real top-level filePath key.
        let fix = ToolcallBadFilepathFix::new();
        let args = r#"{"content":"write it like {\"filePath\": \"x\"} please","filePath":"/real/path"}"#;
        serde_json::from_str::<Value>(args).expect("fixture must be valid JSON");

        // Then detection stays false (old substring heuristic counted 2 -> RED).
        assert!(!fix.is_malformed(args), "content-embedded decoy must not trigger");

        // Same for the closing-quote-completion decoy: the value ends in
        // `\"filePath` so its closing quote completes a raw `"filePath"`
        // substring; the old heuristic counted it plus the real key = 2 (RED).
        let completion_decoy = r#"{"content":"say \"filePath","filePath":"/real/path"}"#;
        serde_json::from_str::<Value>(completion_decoy).expect("decoy fixture must be valid JSON");
        assert!(
            !fix.is_malformed(completion_decoy),
            "value-completion `\"filePath\"` substring must not trigger"
        );

        // And the buffered path leaves the response untouched.
        let response = serde_json::json!({
            "choices": [{
                "message": {
                    "tool_calls": [{
                        "index": 0,
                        "function": { "name": "write", "arguments": args }
                    }]
                }
            }]
        });
        assert!(!fix.applies(&response), "applies() must not fire on a decoy");
        let (result, action) = fix.apply(response.clone());
        assert!(!action.detected(), "no fix action for a decoy");
        assert_eq!(result, response);
    }

    #[test]
    fn test_real_duplicate_top_level_keys_malformed() {
        // Given real duplicate top-level filePath keys, in both the
        // valid-JSON and the malformed (missing-colon) variant.
        let fix = ToolcallBadFilepathFix::new();
        let valid_dup = r#"{"filePath":"/path1","filePath":"/path2"}"#;
        serde_json::from_str::<Value>(valid_dup).expect("valid-JSON dup fixture");
        let malformed_dup = r#"{"content":"code","filePath":"/path","filePath"/path"}"#;

        // Then both are malformed (green before AND after the swap).
        assert!(fix.is_malformed(valid_dup), "valid JSON with dup keys is malformed");
        assert!(fix.is_malformed(malformed_dup), "malformed dup payload is malformed");
    }

    #[test]
    fn test_nested_only_filepath_not_malformed() {
        // Given a purely nested filePath key. Old heuristic already said false
        // here (count == 1, valid JSON) - pinned so it stays false under the
        // structural scanner.
        let fix = ToolcallBadFilepathFix::new();
        let args = r#"{"meta":{"filePath":"/x"},"content":"hi"}"#;
        serde_json::from_str::<Value>(args).expect("nested fixture must be valid JSON");
        assert!(!fix.is_malformed(args), "nested-only filePath must not trigger");
    }

    #[test]
    fn test_duplicate_inside_nested_not_malformed() {
        // Given duplicate filePath keys INSIDE a nested object and none at the
        // top level. Old heuristic counted 2 and triggered (RED); the depth-1
        // scanner sees zero top-level keys.
        let fix = ToolcallBadFilepathFix::new();
        let args = r#"{"meta":{"filePath":"/a","filePath":"/b"},"content":"x"}"#;
        serde_json::from_str::<Value>(args).expect("nested-dup fixture must be valid JSON");
        assert!(
            !fix.is_malformed(args),
            "duplicate keys below depth 1 are not this fix's schema violation"
        );
    }

    #[test]
    fn test_unparseable_garbage_malformed() {
        // Given unparseable payloads with and without a filePath literal.
        let fix = ToolcallBadFilepathFix::new();
        let garbage_no_key = r#"{"key": "value" broken"#;
        let garbage_with_key = r#"{"filePath": "/path" broken"#;

        // Then BOTH are malformed: validity alone carries the detection
        // (the no-key variant is the behavior flip pinned above).
        assert!(fix.is_malformed(garbage_no_key), "unparseable garbage is malformed");
        assert!(fix.is_malformed(garbage_with_key), "invalid filePath JSON is malformed");
    }

    #[test]
    fn test_escaped_quote_decoy_keys_not_malformed() {
        // Given escaped-quote decoys: a value ending in `\"filePath"` and a key
        // that merely CONTAINS the target between escaped quotes.
        let fix = ToolcallBadFilepathFix::new();
        let value_decoy = r#"{"msg":"he said \"filePath"}"#;
        let key_decoy = r#"{"say\"filePath\"x":1,"filePath":2}"#;
        serde_json::from_str::<Value>(value_decoy).expect("value decoy must be valid JSON");
        serde_json::from_str::<Value>(key_decoy).expect("key decoy must be valid JSON");

        // Then neither triggers: one (or zero) real depth-1 key each.
        assert!(!fix.is_malformed(value_decoy), "escaped-quote value must not trigger");
        assert!(!fix.is_malformed(key_decoy), "decoy key containing target must not trigger");
    }

    #[test]
    fn test_unicode_escape_key_counts_as_real_duplicate() {
        // Given a duplicate expressed as a `\u0050` Unicode escape key
        // (`file\u0050ath` decodes to `filePath`).
        let fix = ToolcallBadFilepathFix::new();
        let args = r#"{"file\u0050ath":"/a","filePath":"/b"}"#;
        serde_json::from_str::<Value>(args).expect("escaped-key fixture must be valid JSON");

        // Then it triggers: keys compare decoded (old literal heuristic missed
        // this duplicate entirely - the false-negative twin of B-M1).
        assert!(fix.is_malformed(args), "escaped-key duplicate must trigger");
    }

    #[test]
    fn test_multibyte_and_escaped_content_duplicates_malformed() {
        // Given real duplicates riding alongside multibyte and escaped-quote
        // content (the shapes that previously relied on miscounting).
        let fix = ToolcallBadFilepathFix::new();
        let cjk_dup = r#"{"content":"你好世界","filePath":"/路径/文件.rs","filePath":"/第二"}"#;
        let escaped_content_dup = r#"{"content":"x = \"filePath\"; y","filePath":"/a","filePath":"/b"}"#;
        serde_json::from_str::<Value>(cjk_dup).expect("CJK fixture must be valid JSON");
        serde_json::from_str::<Value>(escaped_content_dup).expect("escaped fixture must be valid JSON");

        // Then both trigger on the structural count of 2 (green AND after).
        assert!(fix.is_malformed(cjk_dup), "CJK duplicate payload must trigger");
        assert!(
            fix.is_malformed(escaped_content_dup),
            "escaped-quote content with real dups must trigger"
        );
    }

    // ============================================================
    // TASK 22 (B-H1): fail-safe on fixer errors
    // ============================================================
    // An unparseable-but-triggering payload whose schema surgery is impossible
    // must return Err (registry then logs Failed and forwards the ORIGINAL),
    // never the destructive "{}" fallback.

    fn fuzz_response(arguments: Option<&str>) -> Value {
        let call = match arguments {
            Some(args) => serde_json::json!({
                "index": 0,
                "function": { "name": "write", "arguments": args }
            }),
            None => serde_json::json!({
                "index": 0,
                "function": { "name": "write" }
            }),
        };
        serde_json::json!({
            "choices": [{
                "message": { "tool_calls": [call] }
            }]
        })
    }

    #[test]
    fn test_apply_with_context_unparseable_irreparable_returns_err() {
        use super::ResponseFix;

        let fix = ToolcallBadFilepathFix::new();
        let args = r#"{"content":"x",,"filePath":garbage}"#;
        let response = fuzz_response(Some(args));
        let request = serde_json::json!({});
        assert!(fix.applies(&response), "payload must trigger the fix");

        let outcome = fix.apply_with_context(response, &request);

        assert!(outcome.is_err(), "irreparable payload must Err, got {outcome:?}");
    }

    #[test]
    fn test_apply_unparseable_irreparable_keeps_original_arguments() {
        let fix = ToolcallBadFilepathFix::new();
        let args = r#"{"content":"x",,"filePath":garbage}"#;
        let response = fuzz_response(Some(args));

        let (result, action) = fix.apply(response);

        let args_out = result["choices"][0]["message"]["tool_calls"][0]["function"]["arguments"]
            .as_str()
            .expect("arguments must stay a string");
        assert_eq!(args_out, args, "original arguments must be preserved verbatim");
        assert_ne!(
            args_out, "{}",
            "the destructive empty-object fallback must never reach clients"
        );
        assert!(
            matches!(action, FixAction::Failed { .. }),
            "irreparable payload must report Failed, got {action:?}"
        );
    }

    #[test]
    fn test_fuzz_malformed_payloads_never_panic_and_keep_original_or_valid() {
        let fix = ToolcallBadFilepathFix::new();
        let cjk_base = r#"{"content":"中文测试内容","filePath":"/路径/文件.rs","filePath"/坏路径"}"#;
        let cases: Vec<Option<&str>> = vec![
            Some(r#"{"content":"x",,"filePath":garbage}"#),
            Some(r#"{"content":"a"#),
            Some(&cjk_base[..cjk_base.char_indices().nth(10).map(|(i, _)| i).unwrap_or(cjk_base.len())]),
            Some(&cjk_base[..cjk_base.char_indices().nth(23).map(|(i, _)| i).unwrap_or(cjk_base.len())]),
            Some(r#"{"filePath":"/x/\ud800","y":1"#),
            Some(r#"{"file\u0050ath":"/a","filePath"/b"#),
            Some(""),
            Some("   {"),
            Some(r#"{"filePath":"#),
            None,
        ];

        for args in cases {
            let response = fuzz_response(args);
            let (result, _action) = fix.apply(response.clone());
            let args_out = result["choices"][0]["message"]["tool_calls"][0]
                .get("function")
                .and_then(|f| f.get("arguments"))
                .and_then(|a| a.as_str());
            match (args, args_out) {
                (None, None) => assert_eq!(result, response, "argument-less call must pass through"),
                (Some(input), Some(out)) => assert!(
                    out == input || fix.is_valid_json(out),
                    "output must be the original or valid JSON, got: {out}"
                ),
                _ => panic!("tool call slot mutated shape for input {args:?}: {result}"),
            }
        }
    }

    #[test]
    fn test_fix_arguments_candidate_invalid_reports_rebuild_error() {
        let fix = ToolcallBadFilepathFix::new();
        // Pattern found, value terminated, but the truncated candidate
        // `[{"filePath":"/x"}` can never parse - the Rebuild failure class.
        let args = r#"[{"filePath":"/x"}garbage"#;
        let outcome = fix.fix_arguments(args);
        assert!(
            matches!(outcome, Err(FixError::Rebuild(_))),
            "truncated candidate that stays invalid must Err(Rebuild), got {outcome:?}"
        );
    }

    #[test]
    fn test_apply_with_context_matches_apply_on_repairable_payloads() {
        use super::ResponseFix;

        let fix = ToolcallBadFilepathFix::new();
        let request = serde_json::json!({});
        for args in [
            r#"{"filePath":"/path1","filePath":"/path2"}"#,
            r#"{"content":"中文测试内容","filePath":"/x/中文/file.rs","filePath"/x/bad"}"#,
            r#"{"content":"esc","filePath":"/x/\u4e2d/file.rs","filePath"/x/bad"}"#,
        ] {
            let response = fuzz_response(Some(args));
            let (applied, apply_action) = fix.apply(response.clone());
            let (contextual, ctx_action) = fix
                .apply_with_context(response, &request)
                .expect("repairable payload must be Ok");
            assert_eq!(
                serde_json::to_string(&applied).unwrap(),
                serde_json::to_string(&contextual).unwrap(),
                "apply() and apply_with_context() must agree byte-for-byte for: {args}"
            );
            assert_eq!(format!("{apply_action:?}"), format!("{ctx_action:?}"));
        }
    }

    // ============================================================
    // TASK 25 (B-M2): buffered duplicate keys keep FIRST, matching streaming
    // ============================================================
    // A valid-JSON payload with duplicate depth-1 `filePath` keys collapsed to
    // the LAST occurrence inside serde_json's Value map, while the streaming
    // path's client kept the FIRST value (its bytes were forwarded before the
    // object closed). Task 29 deleted the streaming accumulator machinery;
    // this test now pins the buffered path against the literal FIRST winner
    // the streaming path used to deliver.

    #[test]
    fn test_buffered_duplicate_keeps_first_matching_streaming_winner() {
        let fix = ToolcallBadFilepathFix::new();
        let args = r#"{"filePath":"/first","content":"x","filePath":"/last"}"#;

        // Given: a valid-JSON duplicate payload (detection is structural).
        serde_json::from_str::<Value>(args).expect("dup fixture must be valid JSON");
        assert!(fix.is_malformed(args), "duplicate keys must trigger");

        // When: the buffered path repairs it.
        let fixed = fix.fix_arguments(args).expect("valid dup stays repairable");
        let parsed: Value = serde_json::from_str(&fixed).expect("buffered fix must be valid JSON");

        // Then: the FIRST value wins - the literal documented streaming winner.
        assert_eq!(
            parsed["filePath"].as_str(),
            Some("/first"),
            "buffered winner must be the first occurrence, fixed = {fixed}"
        );
        assert_eq!(parsed["content"].as_str(), Some("x"), "non-dup field must survive");
    }

    #[test]
    fn test_buffered_duplicate_cjk_first_value_wins() {
        let fix = ToolcallBadFilepathFix::new();
        let args = r#"{"content":"你好世界","filePath":"/第一/文件.rs","filePath":"/第二"}"#;
        serde_json::from_str::<Value>(args).expect("CJK dup fixture must be valid JSON");

        let response = fuzz_response(Some(args));
        let (result, action) = fix.apply(response);

        let args_out = result["choices"][0]["message"]["tool_calls"][0]["function"]["arguments"]
            .as_str()
            .expect("arguments must remain a string");
        let parsed: Value = serde_json::from_str(args_out).expect("CJK dup fix must be valid JSON");
        assert_eq!(
            parsed["filePath"].as_str(),
            Some("/第一/文件.rs"),
            "multibyte first value must win, got {args_out}"
        );
        assert_eq!(parsed["content"].as_str(), Some("你好世界"));
        assert!(matches!(action, FixAction::Fixed { .. }));
    }

    #[test]
    fn test_buffered_triple_duplicate_keeps_first() {
        let fix = ToolcallBadFilepathFix::new();
        let args = r#"{"filePath":"/one","content":"x","filePath":"/two","filePath":"/three"}"#;

        let fixed = fix.fix_arguments(args).expect("triple dup stays repairable");
        let parsed: Value = serde_json::from_str(&fixed).expect("triple dup fix must be valid JSON");
        assert_eq!(parsed["filePath"].as_str(), Some("/one"), "got {fixed}");
        assert_eq!(parsed["content"].as_str(), Some("x"));
        assert_eq!(top_level_key_count(&fixed, "filePath"), 1, "all later dups dropped");
    }

    #[test]
    fn test_buffered_escaped_key_duplicate_first_wins() {
        // The task-23 scanner decodes key escapes (`file\u0050ath` == "filePath"),
        // so the escaped key FIRST is the winner the scanner reports.
        let fix = ToolcallBadFilepathFix::new();
        let args = r#"{"file\u0050ath":"/first","filePath":"/last"}"#;
        serde_json::from_str::<Value>(args).expect("escaped-key dup fixture must be valid JSON");
        assert!(fix.is_malformed(args), "escaped-key duplicate must trigger");

        let fixed = fix.fix_arguments(args).expect("escaped-key dup stays repairable");
        let parsed: Value = serde_json::from_str(&fixed).expect("escaped-key dup fix must be valid JSON");
        assert_eq!(parsed["filePath"].as_str(), Some("/first"), "got {fixed}");
    }

    /// P4-T7 [B7]: the dup-`filePath` repair must be BYTE-PRESERVING. The old path
    /// round-tripped the whole document through serde_json::Value (no
    /// arbitrary_precision), corrupting big integers and high-precision decimals
    /// in NON-duplicate fields — and the winner value itself. Byte surgery keeps
    /// every surviving byte verbatim. These are the plan's exact B7 reproductions.
    #[test]
    fn test_duplicate_filepath_repair_is_byte_preserving() {
        let fix = ToolcallBadFilepathFix::new();

        // Big integer in a non-duplicate field: `size` must survive exactly.
        let args = r#"{"content":"c","size":123456789012345678901234567890,"filePath":"/a","filePath":"/b"}"#;
        let fixed = fix.fix_arguments(args).expect("dup must stay repairable");
        assert!(
            fixed.contains(r#""size":123456789012345678901234567890"#),
            "big integer must be byte-identical, got {fixed}"
        );
        let parsed: Value = serde_json::from_str(&fixed).expect("fixed must be valid JSON");
        assert_eq!(parsed["filePath"].as_str(), Some("/a"), "first wins");
        assert_eq!(parsed["content"].as_str(), Some("c"));

        // High-precision decimal in a non-duplicate field.
        let args = r#"{"content":"c","x":0.12345678901234567890123456789,"filePath":"/a","filePath":"/b"}"#;
        let fixed = fix.fix_arguments(args).expect("dup must stay repairable");
        assert!(
            fixed.contains(r#""x":0.12345678901234567890123456789"#),
            "high-precision decimal must be byte-identical, got {fixed}"
        );
        let parsed: Value = serde_json::from_str(&fixed).expect("fixed must be valid JSON");
        assert_eq!(parsed["filePath"].as_str(), Some("/a"), "first wins");

        // Control: u64::MAX (the old path's corruption boundary) survives exactly.
        let args = r#"{"content":"c","size":18446744073709551615,"filePath":"/a","filePath":"/b"}"#;
        let fixed = fix.fix_arguments(args).expect("dup must stay repairable");
        assert!(
            fixed.contains(r#""size":18446744073709551615"#),
            "u64::MAX must survive, got {fixed}"
        );
    }

    /// P4-T7 [B7]: pretty-printed input keeps its formatting — the surgery cuts
    /// bytes, it does not re-serialize.
    #[test]
    fn test_duplicate_filepath_repair_preserves_formatting() {
        let fix = ToolcallBadFilepathFix::new();
        let args = "{\n  \"content\":\"x\",\n  \"filePath\":\"/a\",\n  \"filePath\":\"/b\"\n}";
        let fixed = fix.fix_arguments(args).expect("dup must stay repairable");
        assert_eq!(fixed, "{\n  \"content\":\"x\",\n  \"filePath\":\"/a\"\n}");
        let parsed: Value = serde_json::from_str(&fixed).expect("fixed must be valid JSON");
        assert_eq!(parsed["filePath"].as_str(), Some("/a"));
    }

    /// P4-T8 [B8]: a recursion-limit parse failure is a DEEP document, not a
    /// syntax error. Deep-but-valid arguments with no duplicate filePath must
    /// NOT be classified malformed — otherwise the repair path runs on a
    /// document that was never broken and logs a Failed action (pure noise; the
    /// fail-safe already kept the bytes). These are the plan's B8 fixtures.
    #[test]
    fn deep_but_valid_arguments_are_not_malformed() {
        let fix = ToolcallBadFilepathFix::new();
        // 130 nested arrays: beyond serde's 128 recursion limit, valid JSON, no
        // filePath at all (the exact REPRO3 fixture).
        let deep_array = format!("{}1{}", "[".repeat(130), "]".repeat(130));
        assert!(
            serde_json::from_str::<Value>(&deep_array).is_err(),
            "fixture must trip the recursion limit"
        );
        assert!(!fix.is_malformed(&deep_array), "deep-but-valid array must not be malformed");

        // A deep OBJECT with a single filePath: still not malformed.
        let deep_inner = format!("{}1{}", "[".repeat(130), "]".repeat(130));
        let deep_single = format!(r#"{{"meta":{}, "filePath":"/a"}}"#, deep_inner);
        assert!(
            serde_json::from_str::<Value>(&deep_single).is_err(),
            "object fixture must be deep"
        );
        assert!(
            !fix.is_malformed(&deep_single),
            "deep-but-valid object with one filePath must not be malformed"
        );
    }

    /// P4-T8 [B8]: the recursion-limit marker is serde_json's message prefix.
    /// An upgrade that changes it degrades detection to the pre-T8 behavior
    /// (noise), never to corruption — this test pins the current shape so the
    /// degradation is loud at test time, not silent in production.
    #[test]
    fn recursion_limit_error_shape_is_pinned() {
        let deep = format!("{}1{}", "[".repeat(130), "]".repeat(130));
        let e = serde_json::from_str::<Value>(&deep).unwrap_err();
        assert!(e.is_syntax());
        assert!(
            e.to_string().starts_with("recursion limit exceeded"),
            "serde_json recursion-limit message shape changed; is_recursion_limit needs updating: {e}"
        );
        assert!(is_recursion_limit(&e));
        // A genuine syntax error is NOT a recursion limit.
        let syn = serde_json::from_str::<Value>(r#"{"a":}"#).unwrap_err();
        assert!(
            !is_recursion_limit(&syn),
            "a genuine syntax error must not be mistaken for the recursion limit"
        );
    }

    /// P4-T8 [B8] / plan After-note: a deep object WITH a duplicate filePath IS
    /// malformed (the fix's contract), but the repair fail-safes — the surgery
    /// branch needs `from_str` (which the recursion limit blocks), so truncation
    /// runs and cannot rebuild a deep doc -> Err -> the registry keeps the
    /// ORIGINAL bytes. This is the minimal outcome the plan recorded; repairing
    /// deep-with-dups would require making the surgery gate limit-free.
    #[test]
    fn deep_with_duplicate_file_path_is_malformed_and_fail_safes() {
        let fix = ToolcallBadFilepathFix::new();
        let deep_inner = format!("{}1{}", "[".repeat(130), "]".repeat(130));
        let args = format!(r#"{{"meta":{}, "filePath":"/a", "filePath":"/b"}}"#, deep_inner);
        assert!(fix.is_malformed(&args), "deep duplicate filePath must trigger");
        let response = fuzz_response(Some(&args));
        let (result, action) = fix.apply(response.clone());
        assert_eq!(result, response, "fail-safe must preserve the original bytes");
        assert!(matches!(action, FixAction::Failed { .. }), "a failed repair is recorded");
    }

    #[test]
    fn test_buffered_nested_duplicates_untouched_and_single_key_byte_identical() {
        let fix = ToolcallBadFilepathFix::new();

        // Duplicates ONLY inside a nested object: never the fix's problem
        // (task-23 depth discipline) - response passes through untouched.
        let nested_dups = r#"{"meta":{"filePath":"/a","filePath":"/b"},"content":"x"}"#;
        let response = fuzz_response(Some(nested_dups));
        assert!(!fix.applies(&response), "nested dups must not trigger");
        let (result, action) = fix.apply(response.clone());
        assert!(!action.detected());
        assert_eq!(result, response, "nested-dup response must be byte-identical");

        // Nested dups PLUS exactly one top-level key: single winner, untouched.
        let nested_plus_one = r#"{"meta":{"filePath":"/a","filePath":"/b"},"filePath":"/keep"}"#;
        let response = fuzz_response(Some(nested_plus_one));
        let (result, action) = fix.apply(response.clone());
        assert!(!action.detected());
        assert_eq!(result, response, "single top-level key must be byte-identical");

        // P4-T7 [B7]: non-duplicate parseable payloads now come out VERBATIM -
        // the byte-surgery path never re-serializes, so formatting and any
        // big-integer / high-precision value survive byte-for-byte. (This block
        // used to assert the pre-task-25 serde round-trip, which NORMALIZED
        // spacing and unescaped keys - i.e. it was not actually byte-identical
        // to the input despite this test's name. T7 removed the round-trip, so
        // the assertion now matches the name: fixed == args.)
        for args in [
            r#"{"content":"x","filePath":"/only"}"#,
            r#"{ "filePath" : "/spaced" }"#,
            r#"{"file\u0050ath":"/escaped-only"}"#,
        ] {
            let fixed = fix.fix_arguments(args).expect("valid non-dup JSON returns verbatim");
            assert_eq!(fixed, args, "non-dup path must be byte-identical to input for: {args}");
        }
    }

    // ============================================================
    // TASK 30 (B-M3): multi-call repairs aggregate into ONE action
    // ============================================================
    // The historical single `overall_action` variable was overwritten by every
    // repair, so a response with two repaired calls reported ONLY the last
    // call's snippets — the earlier repair happened invisibly in the log. The
    // fixer now collects the per-call `FixAction`s into a Vec and folds them
    // into the single action the registry logs once per fix.

    #[test]
    fn task30_two_repaired_calls_aggregate_both_snippets() {
        let fix = ToolcallBadFilepathFix::new();
        let response = serde_json::json!({
            "choices": [{
                "message": { "tool_calls": [
                    { "index": 0, "function": { "name": "write", "arguments": r#"{"filePath":"/first","filePath":"/dup-a"}"# } },
                    { "index": 1, "function": { "name": "write", "arguments": r#"{"filePath":"/second","filePath":"/dup-b"}"# } }
                ] }
            }]
        });

        let (result, action) = fix.apply(response);

        // Both calls are really repaired (per-call FIRST-wins, task 25).
        for (idx, winner) in [(0, "/first"), (1, "/second")] {
            let args_out = result["choices"][0]["message"]["tool_calls"][idx]["function"]["arguments"]
                .as_str()
                .unwrap();
            let parsed: Value = serde_json::from_str(args_out).expect("every repaired call must be valid JSON");
            assert_eq!(parsed["filePath"].as_str(), Some(winner), "call {idx} keeps FIRST winner");
        }

        match action {
            FixAction::Fixed {
                original_snippet,
                fixed_snippet,
            } => {
                assert!(
                    original_snippet.contains("/dup-a") && original_snippet.contains("/dup-b"),
                    "the aggregated action must carry EVERY repaired call's original, got: {original_snippet}"
                );
                assert!(
                    fixed_snippet.contains("/first") && fixed_snippet.contains("/second"),
                    "the aggregated fixed snippet must carry every winner, got: {fixed_snippet}"
                );
            }
            other => panic!("aggregated action must be Fixed, got {other:?}"),
        }
    }

    #[test]
    fn task30_single_repair_snippets_pass_through_unchanged() {
        // One repair => the aggregated action is that very action, snippets
        // byte-identical to the pre-task-30 shape (no "1 repairs:" wrapper).
        let fix = ToolcallBadFilepathFix::new();
        let args = r#"{"filePath":"/first","filePath":"/dup"}"#;
        let response = fuzz_response(Some(args));

        let (_, action) = fix.apply(response);

        match action {
            FixAction::Fixed {
                original_snippet,
                fixed_snippet,
            } => {
                assert_eq!(original_snippet, args);
                assert_eq!(fixed_snippet, r#"{"filePath":"/first"}"#);
            }
            other => panic!("expected Fixed, got {other:?}"),
        }
    }
}
