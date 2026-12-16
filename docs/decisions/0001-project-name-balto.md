# ADR-0001: Project name: Balto

- **Status:** Accepted
- **Date:** 2026-12-16

## Decision

The project is called **Balto**. Its mascot is a husky, a sled dog.

## Context

The project needed a name with personality and an animal mascot that can become a logo, in the spirit of Docker's whale or Rust's crab. It had to be easy to say and remember, distinctive in open source, available on GitHub and crates.io, and not tie the project to coding or to one AI provider.

A harness is what a sled dog wears, which gives the project its metaphor:

| Sled team | Balto |
|-----------|-------|
| Musher | The human, who leads |
| Lead dog | The orchestrator |
| Team dogs | Agents and subagents, each pulling with its own context |
| Gangline | The agent runtime loop that ties them together |

Balto led the final leg of the 1925 serum run to Nome.

## Consequences

- `balto` was free on crates.io on 2026-12-16.
- A trademark check (the 1995 Universal film) and domain availability are still pending ([open questions](../open-questions.md)).

## Alternatives rejected

| Alternative | Why not |
|-------------|---------|
| NOUS, ANVIL, FORGE, OUROBOROS | Exploratory only; less personality as a mascot |
| Togo, Pulpo, Muninn | Taken on crates.io |
