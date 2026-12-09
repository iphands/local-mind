// jev TUI part: a decision-stats segment in the built-in footer status row
// (prompt.footer.status — after the health indicators, before the version), e.g.
//   · jev 12 decisions · 2 esc · 3 verdicts · 2 scans/45 files
// Counted server-side (server.ts, per session) and read over the Jev rpc: when the slot
// appears or the router moves to another session, and at the end of every session
// execution. The assistant-footer line under each message (agent · model · duration ·
// tok/s) is built-in and not plugin-extensible; this row is the closest hookable surface.
// Empty (nothing rendered) while jev has made no decisions in the session shown.
import { createSignal } from "solid-js"
import { Plugin } from "@opencode/plugin/tui"
import { Jev } from "./rpc"

export default Plugin.define({
  id: "local-mind.jev.tui",
  setup(context) {
    const [text, setText] = createSignal("")
    const jev = context.client.rpc(Jev)

    // The session this footer belongs to: the slot's props when it has one, else the router
    const sessionID = (props: any): string | undefined => {
      if (props?.sessionID) return props.sessionID
      try {
        const r: any = context.ui.router.current()
        return r?.type === "session" ? r.sessionID : undefined
      } catch {
        return undefined
      }
    }

    const fmt = (s: any, sid: string | undefined): string => {
      const secs = Number(s?.ms || 0) / 1000
      if (!s || (!s.calls && !(secs > 0))) return ""
      const parts: string[] = []
      if (s.calls) parts.push(`${s.calls} desc`)
      if (s.escalations) parts.push(`${s.escalations} esc`)
      if (s.verdicts) parts.push(`${s.verdicts} verd`)
      if (s.reviews) parts.push(`${s.reviews} review${s.reviews === 1 ? "" : "s"}`)
      if (Number.isFinite(secs) && secs > 0) parts.push(`${secs.toFixed(3)}s`)
      return `jev ${parts.join(" · ")}${sid ? "" : " (all sessions)"}`
    }

    const refresh = async (sid: string | undefined) => {
      try {
        const r: any = await jev.summary(sid ? { sessionID: sid } : {})
        setText(fmt(r, sid))
      } catch {
        // server restarting or rpc down: keep the last text
      }
    }

    // Render runs in a reactive scope: when the slot first appears or the router moves to
    // another session, the guard fires one refresh for the new session.
    let lastSid: string | null | undefined = undefined
    const slot = context.ui.slot({
      append: "prompt.footer.status",
      render: (props: any) => {
        const sid = sessionID(props)
        if (sid !== lastSid) {
          lastSid = sid
          refresh(sid)
        }
        return <text>{text()}</text>
      },
    })

    // End of every run (this session's or another's): refresh whatever the router is on
    const stops: (() => void)[] = []
    for (const event of ["session.execution.succeeded", "session.execution.failed", "session.execution.interrupted"]) {
      try {
        stops.push(context.data.on(event, () => refresh(sessionID(undefined))))
      } catch {
        // an event this build does not have: skip it
      }
    }

    return () => {
      for (const stop of stops) stop()
      if (typeof slot === "function") slot()
    }
  },
})