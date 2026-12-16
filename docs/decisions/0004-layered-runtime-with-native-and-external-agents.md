# ADR-0004: Layered runtime with native and external agents

- **Status:** Accepted, amended by ADR-0008
- **Date:** 2026-12-16

## Decision

1. The execution core is separated from integrations and from interfaces, in the layers described in [architecture.md](../architecture.md#layers): Agent Runtime, Context Engine, Tool Runtime, Model Gateway, Orchestrator, and Observability/Recovery under them all. Interfaces (CLI, TUI, API, IDE, MCP server) sit on top and are built after the runtime is validated.
2. The Orchestrator is not the Agent Runtime. The runtime runs one agent; the orchestrator coordinates agents and tasks.
3. Balto runs agents in two modes:
   - **Native:** Balto controls the loop, context, tools, sessions, permissions, and completion.
   - **External:** Balto delegates to an external agent runtime and controls only what its API exposes.
4. MCP is first class, as client and as server, and MCP tools go through the same permission policies as native tools.

## Context

The value of Balto is in controlling the loop and the context. Mixing that core with a given interface or provider would make it impossible to swap either, or to measure the core on its own.

Agent runtimes such as the Claude Agent SDK or OpenCode manage their own prompts, tools, and sessions. Treating them as inference providers would promise control Balto cannot have.

## Consequences

- The runtime can be tested and benchmarked without any interface.
- Every provider and backend goes through one contract, so adding one never touches the loop.
- In external mode, efficiency and observability are limited to what the external API reports. Comparisons between modes must say so.
- More crates and boundaries to maintain from the start. The exact boundary between runtime and orchestrator is still an [open question](../open-questions.md).

## Alternatives rejected

| Alternative | Why not |
|-------------|---------|
| A single crate with the CLI built in | Couples the core to one interface; cannot be reused by a server or an MCP server |
| Only native agents | Throws away runtimes that already work while Balto matures |
| Treat external runtimes as providers | Promises control over prompts and compaction that their APIs do not give |
