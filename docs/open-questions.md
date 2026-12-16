# Open questions

Undecided topics, ordered by the phase that needs them. When one is resolved, remove it from here and link the ADR that answers it.

The project name was answered by [ADR-0001](decisions/0001-project-name-balto.md), and the first inference provider by [ADR-0005](decisions/0005-mvp-uses-local-models-only.md).

## Needed before the first line of code

| Topic | What needs deciding |
|-------|---------------------|
| MVP scope | What the first usable version does beyond local models ([ADR-0005](decisions/0005-mvp-uses-local-models-only.md)), and what it leaves out |
| First toolset | Which tools the first agent can call |
| Core libraries | Async runtime, HTTP client, serialization, and their versions |
| License | Which license the repository uses, if it goes public |

## Needed by phase 1 (minimal runtime)

| Topic | What needs deciding |
|-------|---------------------|
| State and event model | How a session's state and its events are represented |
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
