# ADR-0006: MVP scope

- **Status:** Amended by ADR-0008
- **Date:** 2026-12-16

## Decision

The MVP is a terminal coding agent that runs one native agent on a local repository, with local models ([ADR-0005](0005-mvp-uses-local-models-only.md)). It ships as `v0.1.0` ([ADR-0007](0007-release-please-and-first-version.md)).

| Piece | In the MVP | Later |
|-------|------------|-------|
| Interface | Interactive CLI in the terminal (REPL) | TUI, HTTP server or API, IDE |
| Native tools | Read, write, and edit files; search the repository; run commands | Git as its own tool (until then, through the terminal) |
| Permissions | Approval before writing a file or running a command | Configurable policies, process isolation |
| MCP | MCP client, servers declared in a configuration file | Balto's own MCP server |
| Limits | Maximum iterations per task; cancel with Ctrl+C | Token and cost budgets |
| Session | In memory, for the length of the run | Persistence and resumption |

**Done when** Balto completes a small real task in a repository, such as fixing a failing test, with a local model and at least one MCP server.

## Context

The roadmap's phase 1 alone (one agent, one tool) proves the loop but is not usable for real work, so it gives no feedback on whether the design holds. The MVP takes phase 1 plus the minimum of phases 2 and 6 to do a real task: file and terminal tools, approvals, and an MCP client.

## Consequences

- The loop, the tool runtime, and the MCP client are built together, so their contracts are tested against each other from the start.
- No context engine beyond sending the session history: long tasks will hit the model's context window. Accepted for the MVP.
- Nothing survives a restart.
- Running commands is gated only by a human approval, with no sandbox. Acceptable for a single user on their own machine.

## Alternatives rejected

| Alternative | Why not |
|-------------|---------|
| Phase 1 only (one agent, one simple tool) | Proves nothing a real task would |
| Include the Claude Agent SDK and cloud providers | Out per [ADR-0005](0005-mvp-uses-local-models-only.md) |
| Start with the TUI | Interfaces come after the runtime ([ADR-0004](0004-layered-runtime-with-native-and-external-agents.md)) |
