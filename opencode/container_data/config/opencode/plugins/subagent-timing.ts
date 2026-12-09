// subagent-timing: wall-clock duration of every subagent run (hoodie/neckbeard
// reviews, explore, general, ...), exported to the same InfluxDB llama-proxy
// writes to, so "how long did we spend waiting on reviewers" is a queryable
// time series instead of a vibe.
//
// Why: the subagent tool returns in ~5 ms — it spawns a background job and hands
// back "working in the background (sessionID: ses_...)". Timing the tool call
// therefore measures the spawn, not the review. This plugin waits for the child
// session's terminal execution event (session.execution.succeeded/failed/
// interrupted — data.sessionID identifies the child) and measures spawn→finish.
//
// Zero LLM: pure code — two timestamp reads, one event-stream filter, one HTTP
// POST per finished run. No model call, no jev interaction, no tokens billed,
// nothing on the agent's hot path (the hooks return synchronously; the write is
// fire-and-forget). Influx down => <=2 retries (100/500 ms) => the point is
// dropped with a console.warn line. The agent loop never sees a failure or a
// delay. A run whose child never reports a terminal event (server crash) is
// pruned after MAX_AGE_MS and sends nothing — a missing point, never a
// fabricated one.
//
// Wire shape (bucket llama-metrics, org handsnet, precision ns; timestamp = finish):
//   subagent_run,agent=hoodie,status=completed duration_ms=184223.4 <unix_ns>
// status is completed | error | interrupted. Every subagent is tracked, tagged by
// agent name — filter hoodie/neckbeard in queries:
//   from(bucket:"llama-metrics") |> range(start:-30d)
//     |> filter(fn:(r) => r._measurement == "subagent_run" and r.agent == "hoodie")
//     |> mean()
//
// Config (env overrides; defaults mirror llama-proxy's config.yaml):
//   SUBAGENT_TIMING_INFLUX_URL     default http://noir:8086
//   SUBAGENT_TIMING_INFLUX_ORG     default handsnet
//   SUBAGENT_TIMING_INFLUX_BUCKET  default llama-metrics
//   SUBAGENT_TIMING_INFLUX_TOKEN   token. If unset, the gitignored file
//                                  ~/.config/opencode/plugins/subagent-timing.token
//                                  (first line, trimmed) is read. No token anywhere =>
//                                  the plugin logs once and stays a no-op (no hooks).

import { readFileSync } from "node:fs"
import { homedir } from "node:os"
import { join } from "node:path"

const INFLUX_URL = process.env.SUBAGENT_TIMING_INFLUX_URL || "http://noir:8086"
const INFLUX_ORG = process.env.SUBAGENT_TIMING_INFLUX_ORG || "handsnet"
const INFLUX_BUCKET = process.env.SUBAGENT_TIMING_INFLUX_BUCKET || "llama-metrics"
const MEASUREMENT = "subagent_run"
const REQUEST_TIMEOUT_MS = 5_000
const RETRY_BACKOFF_MS = [100, 500] // one entry per retry after the first attempt
const MAX_AGE_MS = 6 * 60 * 60 * 1_000 // prune runs that never reported back

// Terminal execution events and the status tag each maps to. Names verified
// against the installed opencode binary; unknown names would be ignored by
// ctx.event.subscribe with a server-log warning.
const TERMINAL_EXECUTION: Record<string, string> = {
  "session.execution.succeeded": "completed",
  "session.execution.failed": "error",
  "session.execution.interrupted": "interrupted",
}

const log = (msg: string) => console.warn(`[subagent-timing] ${msg}`)

const tokenFile = () =>
  join(process.env.XDG_CONFIG_HOME || join(homedir(), ".config"), "opencode", "plugins", "subagent-timing.token")

function resolveToken(): { token: string; source: string } | null {
  const env = process.env.SUBAGENT_TIMING_INFLUX_TOKEN?.trim()
  if (env) return { token: env, source: "env" }
  try {
    const file = readFileSync(tokenFile(), "utf8").split("\n")[0].trim()
    if (file) return { token: file, source: tokenFile() }
  } catch {
    // no file (or unreadable): fall through to disabled
  }
  return null
}

// Same policy as llama-proxy's influxdb exporter (tag_value): a tag value comes
// from tool input, so replace line-protocol control characters (<0x20, DEL) and
// the delimiters (',' '=' ' ') with '_' instead of letting them forge a second
// measurement line. The sample is kept.
function tagValue(raw: string): string {
  return raw.replace(/[\u0000-\u001f\u007f,= ]/g, "_")
}

type ParkedCall = { agent: string; t0: number } // tool-call id: before -> after handoff
type WaitingRun = { agent: string; t0: number; callID: string } // child session id: awaiting terminal event
const parkedCalls = new Map<string, ParkedCall>()
const waitingRuns = new Map<string, WaitingRun>()

function prune(): void {
  const now = performance.now()
  for (const [id, p] of parkedCalls) if (now - p.t0 > MAX_AGE_MS) parkedCalls.delete(id)
  for (const [id, w] of waitingRuns) if (now - w.t0 > MAX_AGE_MS) waitingRuns.delete(id)
}

// Bounded writer: first attempt plus RETRY_BACKOFF_MS retries, each capped by
// REQUEST_TIMEOUT_MS. Returns null on success or the last error string on
// exhaustion so the caller logs one drop line. Never rejects.
async function writePoint(url: string, token: string, line: string): Promise<string | null> {
  let lastErr = "unknown error"
  for (let attempt = 0; ; attempt++) {
    try {
      const res = await fetch(url, {
        method: "POST",
        headers: { Authorization: `Token ${token}`, "Content-Type": "text/plain; charset=utf-8" },
        body: line,
        signal: AbortSignal.timeout(REQUEST_TIMEOUT_MS),
      })
      if (res.ok) return null
      lastErr = `HTTP ${res.status} ${res.statusText}`
    } catch (err) {
      lastErr = err instanceof Error ? err.message : String(err)
    }
    if (attempt >= RETRY_BACKOFF_MS.length) return lastErr
    await new Promise((r) => setTimeout(r, RETRY_BACKOFF_MS[attempt]))
  }
}

export default {
  id: "local-mind.subagent-timing",
  setup: async (ctx: any) => {
    if (typeof ctx.tool?.hook !== "function" || typeof ctx.event?.subscribe !== "function") {
      log("ctx.tool.hook / ctx.event.subscribe unavailable; timing disabled")
      return
    }
    const auth = resolveToken()
    if (!auth) {
      log(`no InfluxDB token (env SUBAGENT_TIMING_INFLUX_TOKEN or ${tokenFile()}); timing disabled`)
      return
    }
    const writeURL =
      `${INFLUX_URL}/api/v2/write?org=${encodeURIComponent(INFLUX_ORG)}` +
      `&bucket=${encodeURIComponent(INFLUX_BUCKET)}&precision=ns`

    const emit = (agent: string, status: string, t0: number): void => {
      const ms = performance.now() - t0
      // BigInt: Date.now()*1e6 exceeds Number.MAX_SAFE_INTEGER and would print exponent form
      const tsNs = BigInt(Date.now()) * 1_000_000n
      const line =
        `${MEASUREMENT},agent=${tagValue(agent)},status=${tagValue(status)} ` +
        `duration_ms=${ms.toFixed(1)} ${tsNs}`
      // fire-and-forget: off the hot path; writePoint never rejects
      void writePoint(writeURL, auth.token, line).then((err) => {
        if (err) log(`dropped point after ${RETRY_BACKOFF_MS.length + 1} attempts (${err}): ${line}`)
      })
    }

    await ctx.tool.hook("execute.before", (e: any) => {
      try {
        if (e?.tool !== "subagent" || e.id === undefined) return
        prune()
        const agent = typeof e.input?.agent === "string" && e.input.agent ? e.input.agent : "unknown"
        parkedCalls.set(e.id, { agent, t0: performance.now() })
      } catch (err) {
        log(`execute.before error, passing through: ${err instanceof Error ? err.stack ?? err.message : String(err)}`)
      }
    })

    await ctx.tool.hook("execute.after", (e: any) => {
      try {
        if (e?.tool !== "subagent" || e.id === undefined) return
        const p = parkedCalls.get(e.id)
        if (!p) return // no before (restart mid-run) or already reported: nothing to time
        parkedCalls.delete(e.id)
        // Background spawn result: { output: { sessionID, status, output }, ... }.
        // Hand the wait off to the child session's terminal execution event.
        const childID = typeof e.result?.output?.sessionID === "string" ? e.result.output.sessionID : null
        if (childID) {
          waitingRuns.set(childID, { agent: p.agent, t0: p.t0, callID: e.id })
          return
        }
        // Fallback: no child session id in the result (shape change, or a run that
        // finished inside the tool call). Report the tool-call duration now.
        emit(p.agent, e.status === "completed" ? "completed" : "error", p.t0)
      } catch (err) {
        log(`execute.after error, passing through: ${err instanceof Error ? err.stack ?? err.message : String(err)}`)
      }
    })

    // Terminal execution events: data.sessionID names the child run. Every
    // session's execution ends with one of these, so the map lookup is the
    // filter — the parent's own turns never match waitingRuns.
    const ac = new AbortController()
    void (async () => {
      try {
        for await (const e of ctx.event.subscribe({ types: Object.keys(TERMINAL_EXECUTION), signal: ac.signal })) {
          try {
            const sessionID = e?.data?.sessionID
            if (typeof sessionID !== "string") continue
            const w = waitingRuns.get(sessionID)
            if (!w) continue // not a tracked subagent run, or already reported
            waitingRuns.delete(sessionID)
            emit(w.agent, TERMINAL_EXECUTION[e.type] ?? "error", w.t0)
          } catch (err) {
            log(`subagent-timing event handling error: ${err instanceof Error ? err.stack ?? err.message : String(err)}`)
          }
        }
      } catch (err) {
        log(`subagent-timing event subscription failed: ${err instanceof Error ? err.message : String(err)}`)
      }
    })()

    log(`loaded: ${INFLUX_URL} org=${INFLUX_ORG} bucket=${INFLUX_BUCKET} measurement=${MEASUREMENT} (token: ${auth.source})`)
    return () => ac.abort()
  },
}
