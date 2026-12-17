# ADR-0012: Protocol commands and events of the MVP

- **Status:** Accepted, scope of `AlwaysThisSession` superseded by ADR-0018, amended by ADR-0020
- **Date:** 2026-12-16

## Decision

`balto-protocol` defines the public contract between interfaces and the runtime ([ADR-0009](0009-interfaces-talk-to-the-runtime-through-commands-and-events.md)). In the MVP it has these messages.

### Commands (interface → runtime)

| Command | Purpose |
|---------|---------|
| `StartSession { workspace, model }` | Open a session on a directory with a model |
| `SendPrompt { session, text }` | A user message |
| `ReplyApproval { request, decision }` | Answer an approval request. `decision` is `Once`, `AlwaysThisSession`, or `Reject` |
| `Cancel { session }` | Stop the current turn (Ctrl+C) |
| `Shutdown` | Stop the runtime |

### Events (runtime → interface)

| Event | Purpose |
|-------|---------|
| `SessionStarted` | The session is ready: model and MCP servers connected |
| `TurnStarted` | The agent starts working on a prompt |
| `TextDelta` | A streamed fragment of the answer |
| `ReasoningDelta` | A streamed fragment of the model's reasoning, when the model emits it separately |
| `ToolCallRequested` | The model asks for a tool |
| `ApprovalRequested { request, tool, args }` | The tool call needs the user's approval |
| `ToolCallFinished { result, output }` | The tool call ended; `result` is `Ok` or `Error` |
| `Usage { input, output }` | Tokens used, when the server reports them |
| `TurnFinished { reason }` | The turn ended; `reason` is `Completed`, `IterationLimit`, `Cancelled`, or `Failed` |
| `Error { recoverable }` | A failure of the model, a tool, or an MCP server |

### Rules

- Every event carries the `session_id`, a per-session **sequence number**, and a **timestamp**. The sequence number lets a client that reconnects over a future network transport resume where it left off.
- All commands and events are `serde`-serializable.
- **Adding** a command, an event, or an optional field is compatible. **Removing or changing** one is a breaking change of the protocol, and is released as one ([ADR-0007](0007-release-please-and-first-version.md)).
- Proposed: `AlwaysThisSession` applies to **the same tool with the same arguments** for shell commands (the exact command line), and to **the same tool on any path inside the workspace** for file writes. It never outlives the session.

## Context

The TUI, the non-interactive CLI, and later a GPUI app or an HTTP server all render the same events, so the contract has to cover everything an agent turn shows: streamed output, reasoning, tool calls, approvals, usage, and how the turn ended.

The names follow OpenCode's event stream (`session.text.delta`, `session.tool.called`, `permission.asked`) and its approval replies (`once`, `always`, `reject`) ([OpenCode API](https://opencode.ai/docs/build/api)). Without an "always" reply, every repeated command, such as `cargo test`, would need its own approval.

Local models such as Qwen emit their reasoning in a separate field from the answer; a dedicated event lets the TUI show or hide it.

## Consequences

- The TUI can be built against the contract before the loop is finished, with recorded or fake events.
- Every runtime feature must surface as one of these messages; a feature that needs a new one changes this ADR's successor.
- An "always" approval for any shell command would let the model run anything after one click; scoping it to the exact command line avoids that, at the cost of more prompts.

## Alternatives rejected

| Alternative | Why not |
|-------------|---------|
| Only `Once` and `Reject` | One approval per repeated command makes the agent tiring to use |
| `AlwaysThisSession` for any shell command | One click would hand the model the whole shell |
| No sequence numbers until there is a server | Adding them later changes every event, a breaking change |
