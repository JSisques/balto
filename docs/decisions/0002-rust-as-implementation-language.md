# ADR-0002: Rust as the implementation language

- **Status:** Accepted
- **Date:** 2026-12-16

## Decision

Balto is written in Rust, as a Cargo workspace.

## Context

The runtime is a long-lived process that runs many agents concurrently, streams model responses, executes tools as a security boundary, and must recover cleanly from interruptions. Those needs favour a language with strong typing, explicit error handling, safe concurrency, and a single static binary.

## Consequences

- Provider, backend, and tool abstractions are traits and enums, checked at compile time.
- One binary to install, no interpreter on the target machine.
- Slower iteration than a scripting language; the async ecosystem (runtime, HTTP, persistence) has to be chosen and validated ([open questions](../open-questions.md)).
- Fewer ready-made AI SDKs than Python or TypeScript; provider clients may have to be written in house.

## Alternatives rejected

| Alternative | Why not |
|-------------|---------|
| TypeScript | The language of the tools Balto aims to replace; weaker guarantees for a long-running concurrent runtime |
| Python | Best AI ecosystem, but weak for a concurrent, single-binary runtime that is a security boundary |
| Go | A good fit for concurrency, but a less expressive type system for the provider and tool contracts |
