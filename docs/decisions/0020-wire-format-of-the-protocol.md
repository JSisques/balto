# ADR-0020: Wire format of the protocol

- **Status:** Accepted
- **Date:** 2026-12-17
- **Amends:** [ADR-0012](0012-protocol-commands-and-events.md) (adds a tool call identifier and an error message)

## Decision

`balto-protocol` serializes the commands and events of [ADR-0012](0012-protocol-commands-and-events.md) and the approval scopes of [ADR-0018](0018-scope-of-an-always-approval.md) as follows.

1. **Tagged objects.** Every command, event, decision, and scope is a JSON object with a `type` field in `snake_case`, next to its own fields: `{"type": "send_prompt", "session": "ses_1", "text": "Hi"}`.
2. **Flat events.** An event puts `session_id`, `sequence`, and `timestamp` next to `type` and its fields: `{"session_id": "ses_1", "sequence": 7, "timestamp": 1797465600000, "type": "text_delta", "text": "Hi"}`.
3. **Timestamps** are milliseconds since the Unix epoch, in UTC, as an unsigned integer.
4. **Identifiers** (session, approval request, tool call) are opaque strings. The runtime chooses their form.
5. **Tool arguments** are the JSON text the model produced, as a string, not a parsed object.
6. **Tool calls carry an identifier.** `ToolCallRequested`, `ApprovalRequested`, and `ToolCallFinished` carry `call`, so an interface can match a result or an approval with its request when several calls run in one turn.
7. **Errors carry a message.** `Error { recoverable, message }`: an interface needs something to show.
8. **Approval scopes** are `{"type": "shell", "pattern": "cargo test *"}` or `{"type": "workspace"}`. `ApprovalRequested.scope` is `null` when "always" is not offered.

Points 6 and 7 are additions, compatible under ADR-0012.

## Context

ADR-0012 lists the messages but not their shape on the wire. The shape is part of the contract: once an interface parses it, changing it is a breaking change.

OpenAI-compatible servers return tool arguments as a JSON string, and a model can produce invalid JSON. Keeping the text as it came lets the protocol carry it unchanged and keeps `serde_json` out of the crate's dependencies ([ADR-0011](0011-ddd-and-hexagonal-workspace-layout.md)).

`chrono` is avoided for its advisory ([ADR-0010](0010-core-libraries.md)); an integer timestamp needs no date library and sorts as a number.

## Consequences

- Any language can read the events with a plain JSON parser.
- An interface that wants the arguments as an object parses `args` itself.
- Millisecond timestamps cannot order two events emitted in the same millisecond; `sequence` does.

## Alternatives rejected

| Alternative | Why not |
|-------------|---------|
| Externally tagged enums (serde's default, `{"SendPrompt": {...}}`) | Harder to read and to dispatch on in other languages |
| Events with the payload nested under a `kind` field | One more level for every consumer, for no benefit |
| Tool arguments as `serde_json::Value` | Adds a dependency and cannot carry invalid JSON from the model |
| RFC 3339 timestamps | Needs a date library or hand-written formatting |
| Matching tool results by order instead of an identifier | Breaks when calls run in parallel |
