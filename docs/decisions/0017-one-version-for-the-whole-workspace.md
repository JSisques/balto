# ADR-0017: One version for the whole workspace

- **Status:** Accepted, amended by ADR-0019
- **Date:** 2026-12-16

## Decision

1. Every crate and the `balto` binary share **one version**, declared once in the root `Cargo.toml` and inherited by each member:

```toml
# Cargo.toml (workspace root)
[workspace.package]
version = "0.1.0"
license = "MIT OR Apache-2.0"

# crates/<crate>/Cargo.toml
[package]
version.workspace = true
license.workspace = true
```

2. release-please manages it as **one component**: one release pull request, one `CHANGELOG.md`, one tag `vX.Y.Z` per release ([ADR-0007](0007-release-please-and-first-version.md)). It moves from the `simple` release type to `rust` when the workspace is created.
3. The exact configuration (release type, `extra-files` for `[workspace.package].version` and `Cargo.lock` if needed) is checked with a release-please dry run when the workspace is created, before it is merged.

## Context

The workspace has eight crates and one binary ([ADR-0011](0011-ddd-and-hexagonal-workspace-layout.md)). The crates exist to enforce the architecture, not to be published on their own; users install the `balto` binary.

release-please's `rust` type accepts a `Cargo.toml` "either as a crate or workspace", and its generic TOML updater can set any field of a `.toml` file through `extra-files` ([release-please docs](https://github.com/googleapis/release-please/blob/main/docs/customizing.md)).

## Consequences

- "Balto 0.3.0" means the same thing for every crate.
- A crate whose code did not change still gets a new version with each release.
- If a crate is published separately later (for example `balto-protocol`, for third-party clients), a new ADR gives it its own version.

## Alternatives rejected

| Alternative | Why not |
|-------------|---------|
| One version per crate (release-please manifest with one component per crate) | Nine versions, changelogs, and tags for crates nobody uses on their own |
