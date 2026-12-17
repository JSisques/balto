# Architecture Decision Records

Each file records one decision: what was decided, why, and what it costs.

| ADR | Decision | Status |
|-----|----------|--------|
| [0001](0001-project-name-balto.md) | Project name: Balto | Accepted |
| [0002](0002-rust-as-implementation-language.md) | Rust as the implementation language | Accepted |
| [0003](0003-documentation-and-adrs.md) | Documentation in `docs/`, decisions as ADRs, diagrams in Mermaid | Accepted |
| [0004](0004-layered-runtime-with-native-and-external-agents.md) | Layered runtime with native and external agents | Accepted, amended by ADR-0008 |
| [0005](0005-mvp-uses-local-models-only.md) | The MVP uses local models only | Accepted |
| [0006](0006-mvp-scope.md) | MVP scope | Amended by ADR-0008 |
| [0007](0007-release-please-and-first-version.md) | Releases with release-please, starting at v0.1.0 | Accepted |
| [0008](0008-tui-in-the-mvp.md) | The MVP includes the TUI | Accepted |
| [0009](0009-interfaces-talk-to-the-runtime-through-commands-and-events.md) | Interfaces talk to the runtime through commands and events | Accepted |
| [0010](0010-core-libraries.md) | Core libraries | Accepted |
| [0011](0011-ddd-and-hexagonal-workspace-layout.md) | DDD and hexagonal workspace layout | Accepted |
| [0012](0012-protocol-commands-and-events.md) | Protocol commands and events of the MVP | Accepted, scope of `AlwaysThisSession` superseded by ADR-0018, amended by ADR-0020 |
| [0013](0013-configuration-file.md) | Configuration file | Accepted |
| [0014](0014-ci-checks-and-branch-protection.md) | CI checks and branch protection | Accepted |
| [0015](0015-public-repository-dual-licensed.md) | Public repository, dual-licensed MIT OR Apache-2.0 | Accepted |
| [0016](0016-token-efficiency-is-a-primary-goal.md) | Token efficiency is a primary goal | Accepted |
| [0017](0017-one-version-for-the-whole-workspace.md) | One version for the whole workspace | Accepted, amended by ADR-0019 |
| [0018](0018-scope-of-an-always-approval.md) | Scope of an "always" approval | Accepted |
| [0019](0019-release-please-bumps-the-workspace-version-with-toml-updaters.md) | release-please bumps the workspace version with TOML updaters | Accepted |
| [0020](0020-wire-format-of-the-protocol.md) | Wire format of the protocol | Accepted |
| [0021](0021-toml-crate-for-the-configuration-file.md) | The `toml` crate parses the configuration file | Accepted |

## Template

```markdown
# ADR-NNNN: <decision, as a short sentence>

- **Status:** Proposed | Accepted | Superseded by ADR-NNNN | Amended by ADR-NNNN
- **Date:** YYYY-MM-DD

## Decision

## Context

## Consequences

## Alternatives rejected

| Alternative | Why not |
|-------------|---------|
```
