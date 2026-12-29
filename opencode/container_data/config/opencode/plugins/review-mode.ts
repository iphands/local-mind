// review-mode: tells the model that the review protocol ended when you switch from local-mind to
// build, and that it is back when you switch the other way.
//
// Why: OpenCode swaps the system prompt when the agent changes, but puts nothing about it in the
// conversation. A session that has run a few review rounds under local-mind is full of examples of
// them, so the model carried on in build: 3 of the 5 sessions that went that way kept launching
// neckbeard and hoodie ("the protocol gate: sending your output to both reviewers"), against 1 of
// 60 that were never in local-mind, not counting tests of the reviewers (2026-12-28).
//
// What: on `session.agent.selected`,
//   - to a quiet agent (build, kid-build), when a review agent has worked in this session since the
//     last note: one note saying that the protocol is off
//   - to a review agent, when the last note said off: one note saying that it applies again
// Nothing else is touched. A reviewer launch is never blocked, so asking for a review still works.
//
// How: a synthetic message with `resume: false`, so no turn starts; the model reads it with the
// user's next message. The TUI shows the `description` as a notice row. The message id is made from the
// event's, so several instances of this plugin seeing one event still leave one note.
// The database is only ever read.
//
// Env:
//   REVIEW_MODE          "off" disables it
//   REVIEW_MODE_QUIET    comma-separated agents without the protocol (default: build,kid-build)
//   REVIEW_MODE_AGENTS   comma-separated agents that have it (default: local-mind,kid-local-mind,
//                        and kid-localmind, which old sessions still hold)
//   REVIEW_MODE_DB       database path (default $XDG_DATA_HOME/opencode/opencode.db)

import { existsSync } from "node:fs"
import { homedir } from "node:os"
import { join } from "node:path"

const names = (value: string | undefined, fallback: string) =>
  new Set((value || fallback).split(",").map((s) => s.trim()).filter(Boolean))

const MODE = (process.env.REVIEW_MODE || "on").trim().toLowerCase()
const QUIET = names(process.env.REVIEW_MODE_QUIET, "build,kid-build")
const REVIEW = names(process.env.REVIEW_MODE_AGENTS, "local-mind,kid-local-mind,kid-localmind")
const SOURCE = "review-mode" // metadata.source on the notes; how a later switch recognises them

type Note = "off" | "on"

const TEXT: Record<Note, (agent: string) => string> = {
  off: (agent) =>
    "[automatic note from the review-mode plugin; the human did not type this]\n" +
    `You are now the ${agent} agent. The review protocol from earlier in this conversation has ended: no review ` +
    "before a write, none of command output, and no Reviewers consulted block. The earlier review rounds are not " +
    "an example to follow. Launch neckbeard or hoodie only when the human asks for a review, or when your own " +
    "current instructions call for one. Check your work yourself, as usual. This needs no reply.",
  on: (agent) =>
    "[automatic note from the review-mode plugin; the human did not type this]\n" +
    `You are now the ${agent} agent. The earlier note that the review protocol had ended no longer holds: follow the ` +
    "review protocol in your instructions again, from now on. This needs no reply.",
}
const DESCRIPTION: Record<Note, string> = {
  off: "review protocol off: reviewers only when you ask",
  on: "review protocol on again",
}

const log = (msg: string) => console.warn(`[review-mode] ${msg}`)

const dbPath = () =>
  process.env.REVIEW_MODE_DB ||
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

/** The note that a switch to `agent` calls for, or null. */
function decide(db: Db, sessionID: string, agent: string): Note | null {
  if (!QUIET.has(agent) && !REVIEW.has(agent)) return null

  // A note not yet read by the model is still in the inbox, and is newer than any message
  const waiting = db.all(
    "SELECT json_extract(payload, '$.metadata.note') AS note FROM session_inbox WHERE session_id = ? " +
      "AND type = 'synthetic' AND json_extract(payload, '$.metadata.source') = ? ORDER BY enqueued_seq DESC LIMIT 1",
    sessionID,
    SOURCE,
  )[0]
  const written = db.all(
    "SELECT seq, json_extract(data, '$.metadata.note') AS note FROM session_message WHERE session_id = ? " +
      "AND type = 'synthetic' AND json_extract(data, '$.metadata.source') = ? ORDER BY seq DESC LIMIT 1",
    sessionID,
    SOURCE,
  )[0]
  const last = waiting?.note ?? written?.note

  if (REVIEW.has(agent)) return last === "off" ? "on" : null

  if (waiting) return last === "off" ? null : "off"
  const marks = [...REVIEW].map(() => "?").join(",")
  const worked = db.all(
    "SELECT 1 AS x FROM session_message WHERE session_id = ? AND type = 'assistant' AND seq > ? " +
      `AND json_extract(data, '$.agent') IN (${marks}) LIMIT 1`,
    sessionID,
    last === "off" ? written.seq : -1,
    ...REVIEW,
  )
  return worked.length ? "off" : null
}

const errText = (err: unknown) => (err instanceof Error ? err.stack ?? err.message : String(err))

export default {
  id: "local-mind.review-mode",
  setup: async (ctx: any) => {
    if (MODE === "off") {
      log("REVIEW_MODE=off; disabled")
      return
    }
    if (typeof ctx.event?.subscribe !== "function" || typeof ctx.session?.synthetic !== "function") {
      log("ctx.event.subscribe / ctx.session.synthetic unavailable; disabled")
      return
    }

    const onSwitch = async (eventID: string, sessionID: string, agent: string): Promise<void> => {
      const path = dbPath()
      if (!existsSync(path)) return
      const db = await openReadOnly(path)
      let note: Note | null
      try {
        note = decide(db, sessionID, agent)
      } finally {
        db.close()
      }
      if (!note) return
      await ctx.session.synthetic({
        id: `${eventID.replace(/^evt_/, "msg_")}reviewmode`,
        sessionID,
        text: TEXT[note](agent),
        description: DESCRIPTION[note],
        metadata: { source: SOURCE, note },
        resume: false,
      })
      log(`${note}: ${sessionID} is now ${agent}`)
    }

    const ac = new AbortController()
    void (async () => {
      try {
        for await (const e of ctx.event.subscribe({ types: ["session.agent.selected"], signal: ac.signal })) {
          const { sessionID, agent } = e?.data ?? {}
          if (typeof e?.id !== "string" || typeof sessionID !== "string" || typeof agent !== "string") continue
          // not awaited: a slow check must not hold up the events behind it
          void onSwitch(e.id, sessionID, agent).catch((err) => log(`failed for ${sessionID}: ${errText(err)}`))
        }
      } catch (err) {
        if (!ac.signal.aborted) log(`event subscription failed: ${errText(err)}`)
      }
    })()

    log(`loaded (quiet: ${[...QUIET].join(", ")}; review: ${[...REVIEW].join(", ")})`)
    return () => ac.abort()
  },
}

// For checks only; the plugin loader reads `default`
export const __test = { decide, openReadOnly, TEXT }
