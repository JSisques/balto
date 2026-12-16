# ADR-0011: DDD and hexagonal workspace layout

- **Status:** Accepted
- **Date:** 2026-12-16

## Decision

1. Balto follows **Domain-Driven Design** and **hexagonal architecture** (ports and adapters).
   - **Strategic DDD everywhere:** each layer of [architecture.md](../architecture.md#layers) is a bounded context with its own language.
   - **Tactical DDD where there are real invariants:** the **session is an aggregate**. It enforces rules such as "no tool call runs without its approval", "the iteration limit is never exceeded", and "a cancelled run accepts no more results", and it emits domain events. Contexts without such rules are not forced into aggregates and value objects.
2. **The dependency rule is enforced by Cargo.** The domain and application layers of a context live in a crate that does not depend on Tokio, Reqwest, `rmcp`, or any other infrastructure library. Adapters live in their own crates.
3. **Domain events are not protocol events.** Domain events are internal and may change. The commands and events in `balto-protocol` are the public contract of [ADR-0009](0009-interfaces-talk-to-the-runtime-through-commands-and-events.md). `balto-runtime` translates from one to the other.
4. The MVP workspace:

```text
balto/
├── Cargo.toml
├── crates/
│   ├── balto-protocol        # Published language: public commands and events (serde only)
│   ├── balto-session         # Agent Runtime context: domain (Session aggregate, domain events) + application (use cases, ports)
│   ├── balto-models          # Model Gateway context: domain + ports
│   ├── balto-models-openai   # Adapter: OpenAI-compatible API (reqwest)
│   ├── balto-tools           # Tool Runtime context: domain (tool specs, approval policy) + ports
│   ├── balto-tools-native    # Adapters: files, search, shell
│   ├── balto-tools-mcp       # Adapter: MCP (rmcp)
│   └── balto-runtime         # Host: owns Tokio, wires use cases and adapters, exposes the protocol over channels
└── apps/
    └── balto                 # Driving adapters: TUI and CLI, one binary
```

```mermaid
flowchart TD
    APP["apps/balto<br/>TUI · CLI"] --> RT[balto-runtime]
    APP --> PROTO[balto-protocol]
    RT --> PROTO
    RT --> SES[balto-session]
    RT --> MOA[balto-models-openai]
    RT --> TN[balto-tools-native]
    RT --> TM[balto-tools-mcp]
    SES --> MOD[balto-models]
    SES --> TOOLS[balto-tools]
    MOA --> MOD
    TN --> TOOLS
    TM --> TOOLS
```

5. There is no shared kernel or building-blocks crate yet. It is extracted when a second aggregate needs the same base types.
6. The other crates of the original design (context engine, persistence, cost, orchestrator, MCP server, HTTP server) are added with the phase that needs them, each through its own ADR.

## Context

The owner structures projects with DDD; in `house-radar`, each bounded context has `domain`, `application`, and `infrastructure` folders, and a lint rule guards the dependency direction. In Rust, a crate can only use what its `Cargo.toml` declares, so splitting a context's core from its adapters turns that lint rule into a compile error.

Much of Balto is technical infrastructure. Applying aggregates and value objects everywhere would be ceremony; the session is where the invariants are.

## Consequences

- `cargo build` rejects a domain that imports infrastructure.
- A GPUI app or an HTTP server only needs `balto-protocol` and `balto-runtime`.
- More crates than a module-per-layer layout: eight crates and one app at `v0.1.0`, each with its own `Cargo.toml`.
- Every public event needs a translation from its domain event, even when they look alike.

## Alternatives rejected

| Alternative | Why not |
|-------------|---------|
| One crate per context, with `domain`, `application`, and `infrastructure` modules inside | Rust modules can import anything inside a crate; the dependency rule would depend on review and lints |
| One crate per layer per context (`-domain`, `-application`, `-infrastructure`) | Triples the crates for no gain at this size; domain and application change together |
| The 18 crates of the original design from the start | Crates without code; boundaries guessed before they are needed |
| Protocol events as domain events | Any refactor of the domain would break every client |
