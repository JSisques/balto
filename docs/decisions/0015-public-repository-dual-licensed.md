# ADR-0015: Public repository, dual-licensed MIT OR Apache-2.0

- **Status:** Accepted
- **Date:** 2026-12-16

## Decision

1. The repository [JSisques/balto](https://github.com/JSisques/balto) is **public**.
2. Balto is licensed under **MIT OR Apache-2.0**, at the user's option: `LICENSE-MIT` and `LICENSE-APACHE` at the repository root, and `license = "MIT OR Apache-2.0"` in every crate's `Cargo.toml`.
3. Contributions are accepted under the same dual license, unless stated otherwise.
4. With the repository public, `main` is protected as [ADR-0014](0014-ci-checks-and-branch-protection.md) decided.

## Context

GitHub refused branch protection on the private repository on the free plan (HTTP 403), so pull requests to `main` could only be a convention. Making the repository public enables it at no cost, and the repository had nothing private: its history was scanned for credentials before the change, and its commit email is already public in the owner's homelab repository.

MIT OR Apache-2.0 is the convention of the Rust ecosystem, used by Rust itself and by the core libraries of [ADR-0010](0010-core-libraries.md). Apache-2.0 adds an explicit patent grant; MIT keeps compatibility with GPLv2 projects.

## Consequences

- `main` is protected for free, and Balto can be published on crates.io.
- Everything in the repository, including this documentation, is public from now on.
- Dependencies must be compatible with the dual license; `cargo deny` enforces the allowed licenses once `deny.toml` exists.

## Alternatives rejected

| Alternative | Why not |
|-------------|---------|
| Stay private, with pull requests as a convention | Nothing stops a direct push to `main`, including one by the release token |
| Stay private and pay for GitHub Pro | A cost for no benefit; there is nothing private in the repository |
| MIT only | No patent grant |
| Apache-2.0 only | Incompatible with GPLv2 projects |
| A copyleft license (GPL, AGPL) | Limits who can embed the runtime, against the composability goal |
