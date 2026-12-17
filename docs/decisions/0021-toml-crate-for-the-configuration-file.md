# ADR-0021: The `toml` crate parses the configuration file

- **Status:** Accepted
- **Date:** 2026-12-17

## Decision

1. `balto-runtime` parses `balto.toml` ([ADR-0013](0013-configuration-file.md)) with the **`toml`** crate, version line 1.2, through Serde.
2. It is used with `default-features = false` and only the `std`, `serde`, and `parse` features. Balto reads TOML and never writes it, so the `display` feature (the encoder) is left out.
3. Both files are parsed into untyped tables, merged, resolved for `{env:VAR}`, and only then deserialized into the typed configuration. Unknown keys are rejected.

## Context

[ADR-0010](0010-core-libraries.md) lists the core libraries of the MVP; none of them reads TOML. The configuration of [ADR-0013](0013-configuration-file.md) is TOML, merged table by table, and an invalid file must be reported with its path and line.

`toml` is the TOML library of the Rust ecosystem: Cargo itself uses it. It is dual-licensed MIT OR Apache-2.0, follows TOML 1.1, and its errors carry the byte span of the problem, from which the line is computed.

## Consequences

- A new direct dependency of `balto-runtime`, with its parser crates (`toml_parser`, `winnow`, `toml_datetime`, `serde_spanned`).
- The merge works on plain tables, so it needs no knowledge of the configuration keys; adding a key only touches the typed structs.
- Errors of the typed step (an unknown key, a wrong type) happen after the merge and do not carry a line.

## Alternatives rejected

| Alternative | Why not |
|-------------|---------|
| `toml_edit` | Preserves formatting for editing; Balto only reads |
| `toml-span` | Smaller user base; spans are only needed for syntax errors, which `toml` already locates |
| A layered configuration library (`figment`, `config`) | More dependencies and formats than one TOML file with one merge rule needs |
