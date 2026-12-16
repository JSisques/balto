# Roadmap

What Balto builds next, in order. The runtime comes first, with the TUI as its only interface in the MVP ([ADR-0004](docs/decisions/0004-layered-runtime-with-native-and-external-agents.md), [ADR-0008](docs/decisions/0008-tui-in-the-mvp.md)). What is still undecided is in [open questions](docs/open-questions.md).

When a phase is planned, add its ADRs and issues here. When it ships and is checked, remove it from here.

## Next: v0.1.0, the MVP

A terminal coding agent on a local repository, with local models: the agent loop, file and terminal tools behind approvals, an MCP client, an iteration limit, a TUI, and per-turn token measurement as the baseline for later optimizations ([ADR-0016](docs/decisions/0016-token-efficiency-is-a-primary-goal.md), [ADR-0005](docs/decisions/0005-mvp-uses-local-models-only.md), [ADR-0006](docs/decisions/0006-mvp-scope.md), [ADR-0008](docs/decisions/0008-tui-in-the-mvp.md)). Done when it fixes a failing test in a real repository with a local model and at least one MCP server.

Every question needed before the first line of code is answered. One recommendation, the scope of an "always" approval, is still pending in the [open questions](docs/open-questions.md).

## Phases

| Phase | Builds | Goal |
|-------|--------|------|
| 1. Minimal runtime | One native agent, one provider, the agent loop, basic state, one simple tool, execution limits | Complete a simple task end to end |
| 2. Tool runtime | Filesystem, terminal, Git, tool registry, validation and permissions, error handling | |
| 3. Context engine | Dynamic context, token budgets, file selection, tool results, first compaction, context offloading | |
| 4. Sessions and recovery | Persistence, checkpoints, resumption, events, cancellation and timeouts | |
| 5. Providers and routing | Anthropic, OpenAI, OpenAI-compatible endpoints, local servers, cost metrics, model selection | |
| 6. MCP | MCP client, tool discovery, server management, Balto's own MCP server | |
| 7. Multi-agent | Subagents, isolated contexts, delegation, planning, dependencies, verification | |
| 8. External runtimes | Adapters for runtimes with a supported API: Claude Agent SDK, OpenCode, others | |
| 9. Engineering workflows | GitHub issues, change planning, implementation, tests, review, pull request preparation | |
| 10. Interfaces | Full CLI, a complete TUI, stable API, further integrations | |
