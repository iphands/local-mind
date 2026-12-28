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
// A throw from execute.before blocks the call, and the agent reads the error text as the result:
// it says what is running and that the way to wait is a reply with no tool call.
//
// A job older than MAX_MIN no longer counts, so a reviewer that hangs cannot shut its session out.
// Anything that goes wrong in here lets the call through. The database is only ever read.
//
// Env:
//   REVIEW_GUARD           "off" disables it
//   REVIEW_GUARD_AGENTS    comma-separated reviewers to guard (default: neckbeard,hoodie)
//   REVIEW_GUARD_MAX_MIN   minutes after which a running job is taken for hung (default: 10)
//   REVIEW_GUARD_DB        database path (default $XDG_DATA_HOME/opencode/opencode.db)

import { existsSync } from "node:fs"
import { homedir } from "node:os"
import { join } from "node:path"

const OFF = (process.env.REVIEW_GUARD || "on").trim().toLowerCase() === "off"
const REVIEWERS = new Set(
  (process.env.REVIEW_GUARD_AGENTS || "neckbeard,hoodie").split(",").map((s) => s.trim()).filter(Boolean),
)
const MAX_MS = (Number(process.env.REVIEW_GUARD_MAX_MIN) || 10) * 60_000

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

const errText = (err: unknown) => (err instanceof Error ? err.stack ?? err.message : String(err))

export default {
  id: "local-mind.review-guard",
  setup: async (ctx: any) => {
    if (OFF) {
      log("REVIEW_GUARD=off; disabled")
      return
    }
    if (typeof ctx.tool?.hook !== "function") {
      log("ctx.tool.hook unavailable; disabled")
      return
    }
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
      log(`refused ${e.input.agent} for ${e.sessionID}: ${found.child} is still running`)
      throw new Error(refusal(e.input.agent, found)) // blocks the call
    })
    log(`loaded (reviewers: ${[...REVIEWERS].join(", ")})`)
  },
}

// For checks only; the plugin loader reads `default`
export const __test = { blocker, refusal, openReadOnly }
