// review-continue: keeps local-mind from sitting idle after it posts the
// "Reviewers consulted" block.
//
// Why: a reply with text and no tool call ends the agent's turn, and once both reviews are
// in nothing starts the next one but the human. local-mind's habit is to answer the second
// review with a todowrite, then post the block alone in the next step -- and stop, with the
// work it just announced still to do. The human had to type `continue` (six times in two
// sessions, 2026-12-18/19). agents/local-mind.md forbids it; a long session that already
// holds a few of its own stalls copies them anyway. So two things here:
//
//   1. Reminder (tool `execute.after` on todowrite): while todos remain, one line is added
//      to the todowrite result -- the newest text the model reads before it writes the
//      block -- saying the block must travel with the next tool call. Not while a reviewer
//      is running: then ending the turn is right, and the line, read as "always call a
//      tool", seems to have helped drive an agent to launch 40 subagents just to wait
//      (2026-12-27; see review-guard.ts).
//   2. Auto-continue (`session.execution.succeeded`): when a turn ends in exactly the stall
//      shape, one synthetic message tells the agent to carry on. The shape, all of:
//        - the last message is from a watched agent, finish "stop", no tool call
//        - its text holds the block and nothing after the "My decision" paragraph
//        - the step before it, in the same turn, was a todowrite that left todos open
//        - no background job of the session is still running (that would wake it anyway)
//        - the turn was not itself started by this plugin's message
//      The last rule caps it at one nudge per human message or reviewer notification, so
//      it cannot loop. A turn that ends on the block plus an answer is left alone.
//
// The nudge is a synthetic message: the model reads it as user input, the TUI shows the
// `description` as a notice row. It tells the agent to stop in one line if its decision was
// to wait for the human, so a wrong guess costs one short turn.
//
// The database is only ever read (same read-only open as stop-jobs.ts).
//
// Env:
//   REVIEW_CONTINUE          "off" disables both parts; "remind" keeps only the reminder
//   REVIEW_CONTINUE_AGENTS   comma-separated agent names to watch
//                            (default: local-mind,kid-local-mind; the kid one is tggame's)
//   REVIEW_CONTINUE_DB       database path (default $XDG_DATA_HOME/opencode/opencode.db)

import { existsSync } from "node:fs"
import { homedir } from "node:os"
import { join } from "node:path"

const MODE = (process.env.REVIEW_CONTINUE || "on").trim().toLowerCase()
const AGENTS = new Set(
  (process.env.REVIEW_CONTINUE_AGENTS || "local-mind,kid-local-mind").split(",").map((s) => s.trim()).filter(Boolean),
)
const SOURCE = "review-continue" // metadata.source on the nudge; how a later turn recognises it
const BLOCK = /Reviewers consulted:/
const SETTLE_MS = 400 // let the turn's last rows land, and a human who is typing win

const REMINDER =
  "[turn rule] No reviewer is running now, so a reply with no tool call would end your turn and nothing would " +
  "restart it. If you still owe the Reviewers consulted block, it goes in your next reply together with " +
  "the next tool call. (While a reviewer is running it is the other way round: a reply with no tool call " +
  "is how you wait.)"

const NUDGE_DESCRIPTION = "auto-continue: the turn ended on the Reviewers consulted block"
const NUDGE_TEXT =
  "[automatic message from the review-continue plugin; the human did not type this, and it is not a " +
  "reviewer notification, so STALE-WAKE does not apply]\n" +
  "Your last reply was the Reviewers consulted block with no tool call, and that ended your turn. " +
  "The block is posted: do not repeat it and do not ask the reviewers again. Carry on now with the " +
  'work named in "My decision", starting with a tool call in this reply. If that decision was to ' +
  "wait for the human, say in one line what you are waiting for and stop."

const log = (msg: string) => console.warn(`[review-continue] ${msg}`)

const dbPath = () =>
  process.env.REVIEW_CONTINUE_DB ||
  join(process.env.XDG_DATA_HOME || join(homedir(), ".local", "share"), "opencode", "opencode.db")

type Row = Record<string, any>
type Db = { all: (sql: string, ...params: any[]) => Row[]; close: () => void }

// bun:sqlite inside OpenCode (Bun); node:sqlite when run under Node for checks
async function openReadOnly(path: string): Promise<Db> {
  try {
    const mod: any = await import("bun:sqlite")
    const db = new mod.Database(path, { readonly: true })
    return { all: (sql, ...params) => db.query(sql).all(...params), close: () => db.close() }
  } catch {
    const mod: any = await import("node:sqlite")
    const db = new mod.DatabaseSync(path, { readOnly: true })
    return { all: (sql, ...params) => db.prepare(sql).all(...params), close: () => db.close() }
  }
}

function parse(json: unknown): Row {
  try {
    const v = JSON.parse(String(json))
    return v && typeof v === "object" ? v : {}
  } catch {
    return {}
  }
}

const openTodos = (todos: unknown): boolean =>
  Array.isArray(todos) && todos.some((t) => t?.status === "in_progress" || t?.status === "pending")

// True when the block is the end of the message: after "My decision" there is no further
// paragraph. A block followed by an answer or a question to the human is a finished reply.
function endsOnBlock(text: string): boolean {
  const at = text.lastIndexOf("My decision")
  if (at < 0 || !BLOCK.test(text)) return false
  return !/\n[ \t>]*\n[ \t>]*\S/.test(text.slice(at))
}

const jobRunning = (db: Db, sessionID: string): boolean =>
  db.all("SELECT 1 AS x FROM job WHERE session_id = ? AND status = 'running' LIMIT 1", sessionID).length > 0

type Verdict = { nudge: boolean; reason: string; messageID?: string }

// Decides from the session's stored messages whether its turn just ended in the stall shape.
// `throughSeq` looks at the session as it was at that point (for replaying past turns);
// `checkJobs: false` skips the running-job test, which only describes the present.
function decide(db: Db, sessionID: string, opts: { throughSeq?: number; checkJobs?: boolean } = {}): Verdict {
  const through = opts.throughSeq ?? Number.MAX_SAFE_INTEGER
  const tail = db.all(
    "SELECT id, seq, type, data FROM session_message WHERE session_id = ? AND seq <= ? AND type != 'idle' " +
      "ORDER BY seq DESC LIMIT 2",
    sessionID,
    through,
  )
  const [last, prev] = tail
  if (!last || last.type !== "assistant") return { nudge: false, reason: "last message is not the agent's" }
  const lastData = parse(last.data)
  if (!AGENTS.has(lastData.agent)) return { nudge: false, reason: `agent ${lastData.agent ?? "?"} is not watched` }
  if (lastData.finish !== "stop") return { nudge: false, reason: `finish is ${lastData.finish ?? "?"}` }

  const parts = (messageID: string) =>
    db.all("SELECT type, data FROM session_part WHERE message_id = ? ORDER BY ordinal", messageID).map((p) => ({
      type: p.type as string,
      data: parse(p.data),
    }))
  const lastParts = parts(last.id)
  if (lastParts.some((p) => p.type === "tool")) return { nudge: false, reason: "last message has a tool call" }
  const text = lastParts.filter((p) => p.type === "text").map((p) => String(p.data.text ?? "")).join("\n")
  if (!endsOnBlock(text)) return { nudge: false, reason: "last message does not end on the block" }

  if (!prev || prev.type !== "assistant") return { nudge: false, reason: "no earlier step in this turn" }
  const todowrite = parts(prev.id).filter((p) => p.type === "tool" && p.data.name === "todowrite").pop()
  if (!todowrite) return { nudge: false, reason: "the step before was not a todowrite" }
  if (!openTodos(todowrite.data.state?.input?.todos)) return { nudge: false, reason: "no todos left open" }

  const trigger = db.all(
    "SELECT type, data FROM session_message WHERE session_id = ? AND seq < ? AND type NOT IN ('assistant', 'idle') " +
      "ORDER BY seq DESC LIMIT 1",
    sessionID,
    last.seq,
  )[0]
  if (trigger?.type === "synthetic" && parse(trigger.data).metadata?.source === SOURCE)
    return { nudge: false, reason: "this turn was already started by a nudge" }

  if (opts.checkJobs !== false) {
    if (jobRunning(db, sessionID)) return { nudge: false, reason: "a background job is still running" }
  }
  return { nudge: true, reason: "turn ended on the block after a todowrite, todos open", messageID: last.id }
}

// Adds text to a tool result as the model and the TUI see it, whatever shape `content` has
function withText(result: any, text: string): any {
  const content = result.content
  return {
    ...result,
    content:
      typeof content === "string"
        ? `${content}\n${text}`
        : [...(Array.isArray(content) ? content : []), { type: "text", text }],
  }
}

const sleep = (ms: number) => new Promise((r) => setTimeout(r, ms))
const errText = (err: unknown) => (err instanceof Error ? err.stack ?? err.message : String(err))

export default {
  id: "local-mind.review-continue",
  setup: async (ctx: any) => {
    if (MODE === "off") {
      log("REVIEW_CONTINUE=off; disabled")
      return
    }

    if (typeof ctx.tool?.hook === "function") {
      await ctx.tool.hook("execute.after", async (e: any) => {
        try {
          if (e?.tool !== "todowrite" || e.status !== "completed" || !e.result) return
          if (!AGENTS.has(e.agent) || !openTodos(e.input?.todos)) return
          const path = dbPath()
          if (typeof e.sessionID === "string" && existsSync(path)) {
            const db = await openReadOnly(path)
            try {
              if (jobRunning(db, e.sessionID)) return
            } finally {
              db.close()
            }
          }
          e.result = withText(e.result, REMINDER)
        } catch (err) {
          log(`reminder error, passing through: ${errText(err)}`)
        }
      })
    } else log("ctx.tool.hook unavailable; no todowrite reminder")

    if (MODE === "remind") {
      log(`loaded: reminder only (agents: ${[...AGENTS].join(", ")})`)
      return
    }
    if (typeof ctx.event?.subscribe !== "function" || typeof ctx.session?.synthetic !== "function") {
      log("ctx.event.subscribe / ctx.session.synthetic unavailable; no auto-continue")
      return
    }

    const nudged = new Set<string>() // message ids already nudged by this process
    const check = async (sessionID: string): Promise<void> => {
      await sleep(SETTLE_MS)
      const path = dbPath()
      if (!existsSync(path)) return
      const db = await openReadOnly(path)
      let verdict: Verdict
      try {
        verdict = decide(db, sessionID)
      } finally {
        db.close()
      }
      if (!verdict.nudge || !verdict.messageID || nudged.has(verdict.messageID)) return
      nudged.add(verdict.messageID)
      await ctx.session.synthetic({
        sessionID,
        text: NUDGE_TEXT,
        description: NUDGE_DESCRIPTION,
        metadata: { source: SOURCE, messageID: verdict.messageID },
      })
      log(`nudged ${sessionID} (${verdict.reason})`)
    }

    const ac = new AbortController()
    void (async () => {
      try {
        for await (const e of ctx.event.subscribe({ types: ["session.execution.succeeded"], signal: ac.signal })) {
          const sessionID = e?.data?.sessionID
          if (typeof sessionID !== "string") continue
          // not awaited: a slow check must not hold up the events behind it
          void check(sessionID).catch((err) => log(`check failed for ${sessionID}: ${errText(err)}`))
        }
      } catch (err) {
        log(`event subscription failed: ${errText(err)}`)
      }
    })()

    log(`loaded: reminder + auto-continue (agents: ${[...AGENTS].join(", ")})`)
    return () => ac.abort()
  },
}

// For checks only; the plugin loader reads `default`
export const __test = { decide, endsOnBlock, openTodos, withText, openReadOnly, dbPath, REMINDER, NUDGE_TEXT, SOURCE }
