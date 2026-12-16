# ADR-0007: Releases with release-please, starting at v0.1.0

- **Status:** Accepted (pre-1.0 behaviour and release token proposed)
- **Date:** 2026-12-16

## Decision

1. Releases are made by **release-please** from Conventional Commits on `main`: it keeps a release pull request open, and merging it tags `vX.Y.Z` and updates `CHANGELOG.md`.
2. The first release is **`v0.1.0`**, and it is the MVP ([ADR-0006](0006-mvp-scope.md)).
3. Proposed: **`bump-minor-pre-major: true`**. Before `1.0.0`, a breaking change bumps the minor version (`v0.1.0` → `v0.2.0`), not the major.
4. Proposed: release-please authenticates with a **`RELEASE_PLEASE_TOKEN`** repository secret, a fine-grained token limited to this repository with read and write on contents, pull requests, and issues, as in the owner's homelab. With the default `GITHUB_TOKEN`, the release pull requests it opens would start no workflows, so future CI would never run on them.
5. Until the Cargo workspace exists, release-please uses the `simple` release type. Switching to the `rust` type, which also bumps `Cargo.toml`, is decided with the workspace ([open questions](../open-questions.md)).

## Context

Balto is a Rust project. Cargo treats `0.x` versions as incompatible across minor versions, so in the `0.x` series a breaking change already belongs in the minor number. With release-please's default (`false`), the first `feat!:` would jump straight to `v1.0.0` while the design is still moving.

The homelab chose the default for a reason that does not apply here: its deploy agent gates on the major version.

## Consequences

- `v1.0.0` is a deliberate decision about a stable API, not a side effect of the first breaking change.
- Every commit to `main` must follow Conventional Commits, or it does not reach the changelog.
- Documentation-only commits (`docs:`) produce no release.
- A token without expiration is a standing secret; its scope is one repository.

## Alternatives rejected

| Alternative | Why not |
|-------------|---------|
| `bump-minor-pre-major: false` | Reaches `v1.0.0` on the first breaking change, mid-design |
| Manual tags and changelog | Error-prone; the homelab already proves release-please works for the owner |
| Start at `v1.0.0` | The owner chose `v0.1.0` |
