// review-guard: refuses a reviewer launch while that same reviewer is still at work for the
// same session.
//
// Why: after launching its two reviewers an agent should end its turn and wait. Instead it kept
// calling `subagent` again, with prompts like "Await smoke verification" and "Check review
// status": 40 of the 76 children of one session (Hair Hut, 2026-12-27). Such a child knows
// nothing, answers "Understood, I'll wait", and its answer wakes the agent, which does it again.
// The same habit in another form (follow-ups to a running reviewer, 2026-12-19) was forbidden in
// agents/local-mind.md and came back all the same, so this is done in code.
//
// What: tool `execute.before` on `subagent`, for the reviewers only. The call is refused when
//   - it is a fresh launch, and a child of the same kind, launched by this session in an EARLIER
//     message, still has a running job (several in one message are a panel, and are let through)
//   - it is a follow-up (`sessionID`), and that child still has a running job
// Refusing at once is not enough: told "a reply with no tool call is how to wait", the agent agreed
// and called again a second later, some 20 times per review (2026-12-28). So the call WAITS: it
// comes back when no reviewer of the session is running any more, when the user writes something, or
// after WAIT_S, and says that nothing was launched. One call, one line on the page, and no model steps in the meantime. The
// reviews themselves arrive as they always do, as <background-result> messages.
//
// How: a throw from execute.before would block the call, but the web page then shows a red "Failed".
// So the call is handed to `glob` with a pattern that matches nothing, and execute.after does the
// waiting and puts the message in place of the result. (A hook may only hand over to a tool the
// agent was offered, and cannot answer by itself.) The page says "Started", which is its own word,
// and gets the id of the reviewer that is running, so that a click opens the real review.
//
// A job older than MAX_MIN no longer counts, so a reviewer that hangs cannot shut its session out.
// Anything that goes wrong in here lets the call through. The database is only ever read.
//
// Env:
//   REVIEW_GUARD           "off" disables it; "throw" refuses at once with an error
//   REVIEW_GUARD_AGENTS    comma-separated reviewers to guard (default: neckbeard,hoodie)
//   REVIEW_GUARD_MAX_MIN   minutes after which a running job is taken for hung (default: 10)
//   REVIEW_GUARD_WAIT_S    how long a call may wait for the reviews, in seconds (default: 180)
//   REVIEW_GUARD_DB        database path (default $XDG_DATA_HOME/opencode/opencode.db)

import { existsSync } from "node:fs"
import { homedir } from "node:os"
import { join } from "node:path"

const MODE = (process.env.REVIEW_GUARD || "on").trim().toLowerCase()
const NOTHING = { pattern: "__review-guard-matches-nothing__" }
const REVIEWERS = new Set(
  (process.env.REVIEW_GUARD_AGENTS || "neckbeard,hoodie").split(",").map((s) => s.trim()).filter(Boolean),
)
const MAX_MS = (Number(process.env.REVIEW_GUARD_MAX_MIN) || 10) * 60_000

const WAIT_MS = (Number(process.env.REVIEW_GUARD_WAIT_S) || 180) * 1_000
const POLL_MS = 500

const log = (msg: string) => console.warn(`[review-guard] ${msg}`)

const dbPath = () =>
  process.env.REVIEW_GUARD_DB ||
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

type Call = { sessionID: string; callID?: string; agent: string; childID?: string }
type Running = { child: string; title: string; seconds: number }

/** The running child that makes this call pointless, or null when the call may go ahead. */
function blocker(db: Db, call: Call, now = Date.now()): Running | null {
  const running = db
    .all(
      "SELECT j.child_session_id AS child, j.time_created AS began, s.agent AS agent, s.title AS title " +
        "FROM job j JOIN session_v2 s ON s.id = j.child_session_id " +
        "WHERE j.session_id = ? AND j.status = 'running' AND j.time_created > ? ORDER BY j.time_created DESC",
      call.sessionID,
      now - MAX_MS,
    )
    .filter((r) => (call.childID ? r.child === call.childID : r.agent === call.agent))
  if (!running.length) return null

  // Children launched by the very message this call belongs to are its panel, not a repeat
  let panel = ""
  if (!call.childID && call.callID) {
    panel = db
      .all(
        "SELECT p.data AS data FROM session_part p WHERE p.type = 'tool' AND p.message_id = " +
          "(SELECT message_id FROM session_part WHERE session_id = ? AND call_id = ? LIMIT 1)",
        call.sessionID,
        call.callID,
      )
      .map((r) => String(r.data))
      .join("\n")
  }
  const hit = running.find((r) => !panel.includes(r.child))
  return hit
    ? { child: hit.child, title: String(hit.title ?? ""), seconds: Math.max(0, Math.round((now - hit.began) / 1000)) }
    : null
}

const refusal = (agent: string, r: Running): string =>
  `Not launched: ${agent} is already working on "${r.title}" (${r.child}, started ${r.seconds} s ago). ` +
  "Its review comes to you by itself as a <background-result> message. No other subagent can wait for it, " +
  "check on it or hurry it. Do not call `subagent` again now. If there is other work that does not need the " +
  "review, do that; otherwise reply with one short line and NO tool call. That ends your turn, and the " +
  "review wakes you."

/** True while any reviewer launched by this session is at work. */
function reviewing(db: Db, sessionID: string, now = Date.now()): boolean {
  return db
    .all(
      "SELECT s.agent AS agent FROM job j JOIN session_v2 s ON s.id = j.child_session_id " +
        "WHERE j.session_id = ? AND j.status = 'running' AND j.time_created > ?",
      sessionID,
      now - MAX_MS,
    )
    .some((r) => REVIEWERS.has(r.agent))
}

const sleep = (ms: number) => new Promise((r) => setTimeout(r, ms))

/** True when the user has written something that the agent has not been given yet. */
function userWrote(db: Db, sessionID: string): boolean {
  try {
    return db.all("SELECT 1 AS x FROM session_inbox WHERE session_id = ? AND type = 'user' LIMIT 1", sessionID).length > 0
  } catch {
    return false // another OpenCode, another table: then the message waits for the reviews
  }
}

/** Waits for the session's reviewers, and says why it stopped. */
async function waitForReviews(sessionID: string): Promise<"done" | "user" | "timeout"> {
  const db = await openReadOnly(dbPath())
  try {
    const end = Date.now() + WAIT_MS
    while (reviewing(db, sessionID)) {
      if (userWrote(db, sessionID)) return "user"
      if (Date.now() > end) return "timeout"
      await sleep(POLL_MS)
    }
    await sleep(POLL_MS) // the message with the review is written just after the job ends
    return "done"
  } finally {
    db.close()
  }
}

const waited = (agent: string, r: Running): string =>
  `Nothing was launched: ${agent} was already working on "${r.title}" (${r.child}), so this call waited instead. ` +
  "The reviewers have now finished. Their reviews are the <background-result> messages; go on from those. " +
  "If one is missing, reply with one short line and NO tool call, and it will wake you."

const interrupted = (agent: string, r: Running): string =>
  `Nothing was launched: ${agent} is still working on "${r.title}" (${r.child}), and its review will come by itself. ` +
  "The user has written to you in the meantime: answer that now."

const errText = (err: unknown) => (err instanceof Error ? err.stack ?? err.message : String(err))

export default {
  id: "local-mind.review-guard",
  setup: async (ctx: any) => {
    if (MODE === "off") {
      log("REVIEW_GUARD=off; disabled")
      return
    }
    if (typeof ctx.tool?.hook !== "function") {
      log("ctx.tool.hook unavailable; disabled")
      return
    }
    const refused = new Map<string, { agent: string; sessionID: string; found: Running }>() // by tool call id
    await ctx.tool.hook("execute.before", async (e: any) => {
      let found: Running | null = null
      try {
        const agent = e?.input?.agent
        if (e?.tool !== "subagent" || !REVIEWERS.has(agent) || typeof e.sessionID !== "string") return
        const path = dbPath()
        if (!existsSync(path)) return
        const db = await openReadOnly(path)
        try {
          found = blocker(db, { sessionID: e.sessionID, callID: e.id, agent, childID: e.input.sessionID || undefined })
        } finally {
          db.close()
        }
      } catch (err) {
        log(`error, letting the call through: ${errText(err)}`)
        return
      }
      if (!found) return
      log(`${MODE === "throw" ? "refused" : "holding"} ${e.input.agent} for ${e.sessionID}: ${found.child} is still running`)
      const text = refusal(e.input.agent, found)
      if (MODE === "throw" || typeof e.id !== "string") throw new Error(text) // blocks the call
      if (refused.size > 100) refused.clear() // calls that never came back
      refused.set(e.id, { agent: e.input.agent, sessionID: e.sessionID, found })
      e.tool = "glob"
      e.input = { ...NOTHING }
    })
    await ctx.tool.hook("execute.after", async (e: any) => {
      const told = refused.get(e?.id)
      if (!told) return
      refused.delete(e.id)
      const { agent, sessionID, found } = told
      let end = "timeout"
      try {
        end = await waitForReviews(sessionID)
      } catch (err) {
        log(`error while waiting: ${errText(err)}`)
      }
      const text = (end === "done" ? waited : end === "user" ? interrupted : refusal)(agent, found)
      if (e.status === "completed")
        e.result = { content: [{ type: "text", text }], metadata: { sessionID: found.child, status: "running" } }
      else if (e.error) e.error.message = text
    })
    log(`loaded (reviewers: ${[...REVIEWERS].join(", ")})`)
  },
}

// For checks only; the plugin loader reads `default`
export const __test = { blocker, refusal, waited, reviewing, openReadOnly }
