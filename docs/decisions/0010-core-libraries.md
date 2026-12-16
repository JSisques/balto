# ADR-0010: Core libraries

- **Status:** Accepted
- **Date:** 2026-12-16

## Decision

The MVP is built on these libraries. Versions are the latest stable on crates.io, checked on 2026-12-16; `Cargo.lock` pins the exact versions when the workspace is created.

| Purpose | Crate | Version line |
|---------|-------|--------------|
| Async runtime, owned by the runtime ([ADR-0009](0009-interfaces-talk-to-the-runtime-through-commands-and-events.md)) | `tokio` | 1.54 |
| HTTP client with streaming, for the model adapter | `reqwest` | 0.13 |
| Serialization of commands, events, configuration, and provider payloads | `serde`, `serde_json` | 1.0 |
| Logs and traces | `tracing`, `tracing-subscriber` | 0.1, 0.3 |
| TUI | `ratatui`, with its `crossterm` backend | 0.30 |
| MCP client | `rmcp`, the official Rust SDK | 3.15 |

Usage rules:

- **`rmcp`** is used with `default-features = false`, enabling only what the client needs: `client`, `transport-child-process` (stdio servers), and `transport-streamable-http-client-reqwest` (HTTP servers). This leaves out the default `server`, `macros`, and `chrono` features; `chrono` carries [RUSTSEC-2026-0543](https://rustsec.org/advisories/RUSTSEC-2026-0543.html), as noted in the [rmcp README](https://github.com/modelcontextprotocol/rust-sdk/blob/main/crates/rmcp/README.md).
- **`crossterm`** is used through the version `ratatui` depends on, never as a separate, possibly different, version.
- **Tokio types stay out of the runtime's public API** ([ADR-0009](0009-interfaces-talk-to-the-runtime-through-commands-and-events.md)).

## Context

The libraries were the ones proposed in the original design document. All of them are actively maintained: each had a release in 2026, and `tokio`, `serde`, `tracing`, and `rmcp` within the last two weeks.

`rmcp` supports both MCP transports a client needs: spawning a local server as a child process over stdio, and Streamable HTTP for remote servers.

## Consequences

- One async runtime across the model adapter, tools, and MCP client: `reqwest` and `rmcp` both run on Tokio.
- `rmcp` is on major version 3 and moves fast; MCP itself changes often. Expect breaking upgrades.
- Each new `rmcp` feature, such as OAuth for remote servers, is an explicit addition.

## Alternatives rejected

| Alternative | Why not |
|-------------|---------|
| `async-std` or `smol` | Smaller ecosystem; `reqwest` and `rmcp` are built on Tokio |
| An in-house MCP client | MCP changes often; the official SDK tracks it |
| `rmcp` with default features | Pulls in server code and the `chrono` advisory for no benefit |
| `cursive` or `tui-realm` for the TUI | `ratatui` has the largest ecosystem and is the base of most Rust TUIs |
