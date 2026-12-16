# ADR-0009: Interfaces talk to the runtime through commands and events

- **Status:** Accepted
- **Date:** 2026-12-16

## Decision

1. Every interface (TUI, non-interactive CLI, and later a GPUI desktop app, an HTTP server, or an IDE) talks to the runtime **only** through one contract:
   - **Commands** from the interface to the runtime: start a session, send a prompt, reply to an approval, cancel.
   - **Events** from the runtime to the interface: streamed model output, tool calls and results, approval requests, errors, completion.
2. Commands and events are **serializable** types, so the same contract can later travel over a network transport (HTTP with an event stream) without changing the runtime.
3. In the MVP, the interface and the runtime run **in the same process**, connected by channels. There is no HTTP server in `v0.1.0`.
4. The runtime **owns its async executor** and runs it on its own threads. Its public API does not expose executor-specific types, and the channels it hands to interfaces can be used from any executor.

```mermaid
flowchart LR
    TUI[TUI] & CLI[CLI] & GPUI["GPUI app (later)"] & HTTP["HTTP server (later)"]
    TUI & CLI & GPUI & HTTP -- commands --> RT["Balto runtime<br/>own executor and threads"]
    RT -- events --> TUI & CLI & GPUI & HTTP
```

## Context

OpenCode, the main reference for Balto, splits a server that is the runtime from a TUI that is one of its clients: sessions, prompts, permissions, and MCP are HTTP routes, and clients follow an event stream ([OpenCode API](https://opencode.ai/docs/build/api)). That allows several clients at once, at the cost of designing and maintaining an API.

The owner wants a GPUI interface later. GPUI does not run on Tokio: it has its own foreground executor for rendering (`cx.spawn`) and a background executor (`cx.background_spawn`), and it can consume a channel from a foreground task ([GPUI async docs](https://github.com/zed-industries/gpui/blob/main/docs/src/concepts/async.md)). A runtime that asked its caller to drive its futures would clash with it.

## Consequences

- The TUI, the CLI, GPUI, and a future server are interchangeable clients; adding one never touches the loop.
- Reaching OpenCode's server model later means adding a transport, not redesigning the runtime.
- The event model has to be designed before the TUI, and every runtime feature must be expressible as commands and events, including approvals.
- In the MVP, a session lives only as long as the process that runs it, and only one client can drive it.
- One extra thread boundary between the interface and the runtime.

## Alternatives rejected

| Alternative | Why not |
|-------------|---------|
| Server and clients over HTTP from `v0.1.0`, as OpenCode does | An API to design and maintain before the core is proven; this contract makes it a later addition |
| Interfaces call the loop directly | Couples each interface to the runtime's internals; GPUI and a server could not reuse it |
| The runtime runs on its caller's executor | Breaks with GPUI, which does not run on Tokio |
