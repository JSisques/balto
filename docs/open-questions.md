# Open questions

Undecided topics, ordered by the phase that needs them. When one is resolved, remove it from here and link the ADR that answers it.

Answered so far: the project name ([ADR-0001](decisions/0001-project-name-balto.md)), the first inference provider ([ADR-0005](decisions/0005-mvp-uses-local-models-only.md)), the MVP scope and first toolset ([ADR-0006](decisions/0006-mvp-scope.md), [ADR-0008](decisions/0008-tui-in-the-mvp.md)), the release process ([ADR-0007](decisions/0007-release-please-and-first-version.md)), the interface contract ([ADR-0009](decisions/0009-interfaces-talk-to-the-runtime-through-commands-and-events.md)), the core libraries ([ADR-0010](decisions/0010-core-libraries.md)), the workspace layout ([ADR-0011](decisions/0011-ddd-and-hexagonal-workspace-layout.md)), the protocol of the MVP ([ADR-0012](decisions/0012-protocol-commands-and-events.md)), the configuration file ([ADR-0013](decisions/0013-configuration-file.md)), CI ([ADR-0014](decisions/0014-ci-checks-and-branch-protection.md)), and the license ([ADR-0015](decisions/0015-public-repository-dual-licensed.md)).

## Pending confirmation of a recommendation

| Topic | Recommendation | Where |
|-------|----------------|-------|
| Model adapter | One OpenAI-compatible Chat Completions adapter | [ADR-0005](decisions/0005-mvp-uses-local-models-only.md) |
| Global configuration location | `~/.config/balto/balto.toml` on every platform | [ADR-0013](decisions/0013-configuration-file.md) |
| Token measurement in the MVP | Record per turn the tokens sent and received, and how much of the context each part took | [ADR-0016](decisions/0016-token-efficiency-is-a-primary-goal.md) |
| Scope of an "always" approval | Shell: the exact command line. File writes: the tool, on any path inside the workspace | [ADR-0012](decisions/0012-protocol-commands-and-events.md) |

## Needed before the first line of code

| Topic | What needs deciding |
|-------|---------------------|
| Release type for the workspace | How release-please versions a Cargo workspace of several crates and one binary ([ADR-0007](decisions/0007-release-please-and-first-version.md), [ADR-0011](decisions/0011-ddd-and-hexagonal-workspace-layout.md)) |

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
| Token optimization strategies | Which strategies Balto applies, in which order, decided from measurements ([ADR-0016](decisions/0016-token-efficiency-is-a-primary-goal.md)) | Phase 3 |
| Benchmarks | Tasks and quality criteria to compare tokens, cost, and quality with OpenCode, Claude Code, and Gentle AI | Phase 3 |
| External runtime contract | The `AgentBackend` contract, per integration | Phase 8 |

## Not about code

| Topic | What needs deciding |
|-------|---------------------|
| Trademark | Whether "Balto" conflicts with the 1995 Universal film |
| Domains | Which domain, if any |
| Mascot | The husky logo |
