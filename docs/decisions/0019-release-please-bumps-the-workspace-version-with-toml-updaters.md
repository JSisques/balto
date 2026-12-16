# ADR-0019: release-please bumps the workspace version with TOML updaters

- **Status:** Accepted
- **Date:** 2026-12-16
- **Amends:** [ADR-0017](0017-one-version-for-the-whole-workspace.md) (point 2: switch to the `rust` release type)

## Decision

release-please keeps the **`simple`** release type and bumps the single workspace version ([ADR-0017](0017-one-version-for-the-whole-workspace.md)) with its generic TOML updater:

```json
"extra-files": [
  { "type": "toml", "path": "Cargo.toml", "jsonpath": "$.workspace.package.version" },
  { "type": "toml", "path": "Cargo.lock", "jsonpath": "$.package[?(!@.source)].version" }
]
```

- `Cargo.toml`: the version in `[workspace.package]`, inherited by every crate.
- `Cargo.lock`: every package without a `source`, which in a lock file means a workspace member. Bumping them keeps `cargo build --locked` passing on the release pull request.

## Context

ADR-0017 planned the `rust` release type once the workspace existed. A release-please run against the workspace on 2026-12-16 showed it cannot work with this layout:

- The `rust` updater rejects a root `Cargo.toml` without a `[package]`: "is not a package manifest (might be a cargo workspace)".
- It does not expand glob members (`crates/*`, `apps/*`): "member crates/* declared but did not find Cargo.toml".

The configuration above was then checked on a throwaway branch with the workspace at `0.0.0`: the release pull request changed `[workspace.package].version` and the nine `balto*` entries of `Cargo.lock` to `0.1.0`, and nothing else. The branch and pull request were deleted afterwards.

The JSONPath library release-please uses does not allow method calls in filters, so `startsWith` cannot select the `balto*` packages; the absence of `source` does.

## Consequences

- No `[package]` is needed at the root, and members can stay as globs.
- A path dependency outside the workspace would also lack a `source` and be bumped by mistake. Balto has none; adding one needs this filter revisited.
- If a future release-please version supports virtual workspaces in the `rust` type, switching is a new ADR.

## Alternatives rejected

| Alternative | Why not |
|-------------|---------|
| `rust` release type | Rejects the virtual workspace root, as checked |
| `rust` type with a `[package]` at the root and explicit members | Turns the root into a crate only to satisfy the tool |
| One release-please component per crate (`cargo-workspace` plugin) | Per-crate versions, rejected by ADR-0017 |
