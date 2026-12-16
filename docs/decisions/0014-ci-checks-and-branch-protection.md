# ADR-0014: CI checks and branch protection

- **Status:** Accepted
- **Date:** 2026-12-16

## Decision

1. Every pull request and every push to `main` runs these checks, in `.github/workflows/ci.yml`:

| Check | Protects |
|-------|----------|
| PR title follows Conventional Commits | The commit message of the squash merge, and the version release-please computes from it ([ADR-0007](0007-release-please-and-first-version.md)) |
| `cargo fmt --all --check` | One formatting style |
| `cargo clippy --workspace --all-targets -- -D warnings` | Lints; a warning fails the check |
| `cargo test --workspace`, on **Linux and Windows** | Behaviour on both systems; shell commands and paths differ most between them |
| `cargo deny check` | Security advisories and licenses of the dependencies |

2. `main` is protected: a pull request is required, every check above must pass, and admins cannot bypass it. Merges are squash only, and the branch is deleted after the merge.
3. Every job runs on every pull request, with no path filters: a required check that does not run blocks the merge.
4. Until the Cargo workspace exists, the Rust steps skip themselves and the jobs report success. The `deny.toml` policy is written together with the workspace, where it can be run.

## Context

The owner develops on Windows, and Balto runs shell commands and handles paths, the areas where Linux and Windows differ most. Testing only on Linux would miss them.

`rmcp`'s default `chrono` feature carries a security advisory ([ADR-0010](0010-core-libraries.md)); `cargo deny` catches advisories like that one in the whole dependency tree.

The owner's homelab already uses squash merges, a PR title check, and admin enforcement: the release token acts as its owner, so if admins could bypass protection, the token could push straight to `main`.

## Consequences

- From this ADR on, every change reaches `main` through a pull request; the documents before it were pushed directly to an empty repository.
- The Windows job is the slowest check of every pull request.
- A new advisory in a dependency can fail a pull request that did not touch dependencies.

## Alternatives rejected

| Alternative | Why not |
|-------------|---------|
| Tests on Linux only | Misses the platform the owner works on |
| `cargo audit` instead of `cargo deny` | Covers advisories only, not licenses |
| Merge commits or rebase merges | The squash commit, titled by the PR, is what release-please reads |
