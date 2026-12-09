// jev rpc contract: the server part counts decision-model calls per session and the
// TUI part reads them for the footer status row. summary takes an optional sessionID:
// with one it returns that session's counters, without it the totals over all sessions.
import { Rpc } from "@opencode/plugin/rpc"

const COUNTERS = {
  type: "object",
  properties: {
    calls: { type: "number" },
    escalations: { type: "number" },
    verdicts: { type: "number" },
    reviews: { type: "number" },
    scans: { type: "number" },
    files: { type: "number" },
    ms: { type: "number" },
  },
  required: ["calls", "escalations", "verdicts", "reviews", "scans", "files", "ms"],
  additionalProperties: false,
}

export const Jev = Rpc.define({
  id: "jev",
  methods: {
    summary: {
      input: {
        type: "object",
        properties: { sessionID: { type: "string", minLength: 1 } },
        additionalProperties: false,
      },
      output: COUNTERS,
    },
  },
  events: {},
})