# Open questions

Undecided topics, ordered by the phase that needs them. When one is resolved, remove it from here and link the ADR that answers it.

Answered so far: the project name ([ADR-0001](decisions/0001-project-name-balto.md)), the first inference provider ([ADR-0005](decisions/0005-mvp-uses-local-models-only.md)), the MVP scope and first toolset ([ADR-0006](decisions/0006-mvp-scope.md), [ADR-0008](decisions/0008-tui-in-the-mvp.md)), and the release process ([ADR-0007](decisions/0007-release-please-and-first-version.md)).

## Pending confirmation of a recommendation

| Topic | Recommendation | Where |
|-------|----------------|-------|
| Model adapter | One OpenAI-compatible Chat Completions adapter | [ADR-0005](decisions/0005-mvp-uses-local-models-only.md) |
| Non-interactive CLI mode | Keep it next to the TUI, for scripts, tests, and benchmarks | [ADR-0008](decisions/0008-tui-in-the-mvp.md) |

## Needed before the first line of code

| Topic | What needs deciding |
|-------|---------------------|
| Core libraries | Async runtime, HTTP client, serialization, MCP client, TUI library, and their versions |
| State and event model | How a session's state and its events are represented; the TUI renders these events ([ADR-0008](decisions/0008-tui-in-the-mvp.md)) |
| Workspace layout for the MVP | Which crates exist at `v0.1.0`, and the release-please release type for the Cargo workspace |
| Configuration file | Format and location of the configuration (models, MCP servers, limits) |
| CI | Which checks run on every pull request |
| License | Which license the repository uses, if it goes public |

## Needed by phase 1 (minimal runtime)

| Topic | What needs deciding |
|-------|---------------------|
| Runtime vs orchestrator boundary | Exactly what each one owns |
| Execution limits | Default limits on iterations, time, and budget |

## Needed by later phases

| Topic | What needs deciding | Needed by |
|-------|---------------------|-----------|
| Permissions and isolation | Policy model, approvals, and process isolation for tools | Phase 2 |
| Compaction and recovery strategy | How history is compacted and how a run resumes | Phases 3 and 4 |
| Persistence | Whether SQLite is enough, given concurrency, deployment, and recovery | Phase 4 |
| Benchmarks | Tasks and quality criteria to compare cost and quality with OpenCode and Gentle AI | Phase 5 |
| External runtime contract | The `AgentBackend` contract, per integration | Phase 8 |

## Not about code

| Topic | What needs deciding |
|-------|---------------------|
| Trademark | Whether "Balto" conflicts with the 1995 Universal film |
| Domains | Which domain, if any |
| Mascot | The husky logo |
