# Architecture

Balto is a runtime and harness for AI agents, written in Rust. It owns the agent loop, the context sent to the model, the tools the agent can call, the sessions that survive interruptions, and the coordination between agents.

It is not another chat with tools, nor a clone of an existing coding agent. It is the infrastructure to create, run, observe, and coordinate autonomous agents, software engineering agents first.

Status: design only. Nothing in this document is built yet. The layer split and the two agent modes are decided ([ADR-0004](decisions/0004-layered-runtime-with-native-and-external-agents.md)), and the TUI is the one interface built with the runtime in the MVP, as a client of its events ([ADR-0008](decisions/0008-tui-in-the-mvp.md)); everything else is labelled `proposed` or `not decided`.

## Principles

| Principle | Meaning |
|-----------|---------|
| Control | Balto controls the loop, state, context, tools, and lifecycle of its native agents |
| Efficiency | A primary goal: fewer tokens, fewer calls, lower cost per task completed correctly, without lowering quality. Measured, not promised ([ADR-0016](decisions/0016-token-efficiency-is-a-primary-goal.md)) |
| Provider agnostic | No dependency on one provider, model, or agent runtime |
| Composability | Models, agents, tools, and workflows can be combined |
| Observability | Every decision, call, token, cost, event, and result is recorded |
| Recoverability | A run can be paused, cancelled, resumed, and recovered |
| Security | Explicit permissions, isolation, and execution policies. A model never widens its own permissions by asking |

## Layers

The execution core is separated from integrations and from user interfaces.

```mermaid
flowchart TD
    UI["Interfaces<br/>CLI · TUI · API · IDE · MCP server"]
    ORCH["Orchestration<br/>tasks · planning · workflows · multi-agent"]
    RT["Agent Runtime<br/>loop · state · sessions · events"]
    CTX["Context Engine<br/>memory · prompt · budget · cache"]
    TOOLS["Tool Runtime<br/>tools · MCP client · permissions"]
    GW["Model Gateway<br/>cloud · local · routing"]
    OBS["Observability / Recovery<br/>tracing · cost · checkpoints"]

    UI --> ORCH --> RT
    RT --> CTX
    RT --> TOOLS
    RT --> GW
    CTX --> OBS
    TOOLS --> OBS
    GW --> OBS
```

| Layer | Responsibility |
|-------|----------------|
| Agent Runtime | Runs one native agent: iterations, model responses, tool calls, errors, and completion |
| Context Engine | Decides what the model sees on each iteration: instructions, history, project context, tool results, memory, compaction, and token budgets |
| Model Gateway | One contract for inference providers. Normalizes what is shared without hiding what each API does differently |
| Tool Runtime | Registers, validates, and runs tools: filesystem, terminal, Git, code search, APIs, and MCP tools |
| Orchestrator | Coordinates tasks and agents: which agent runs, on which backend, with which dependencies, and how its result is verified. It is not the runtime |
| Session Engine | Sessions, state, history, events, checkpoints, and recovery after an interruption |
| Permission Engine | Access and approval policies for tools, commands, files, network, and sensitive operations |
| Cost Engine | Tokens, calls, cache, estimated cost, and budgets per session, task, agent, and provider |
| Observability | Traces of every run: decisions, prompts, responses, tools, errors, latency, tokens, and results |

## Interfaces and the runtime

Interfaces talk to the runtime only through serializable **commands** (start a session, send a prompt, reply to an approval, cancel) and **events** (streamed output, tool calls and results, approval requests, errors, completion). In the MVP they share one process, connected by channels; the runtime owns its executor, so a GPUI app or an HTTP server can be added later as one more client ([ADR-0009](decisions/0009-interfaces-talk-to-the-runtime-through-commands-and-events.md)). The commands and events of the MVP are listed in [ADR-0012](decisions/0012-protocol-commands-and-events.md), the approval scopes in [ADR-0018](decisions/0018-scope-of-an-always-approval.md), and their JSON form in [ADR-0020](decisions/0020-wire-format-of-the-protocol.md). They are defined as types in `balto-protocol`, which depends only on `serde`.

```mermaid
flowchart LR
    TUI[TUI] & CLI[CLI] & GPUI["GPUI app (later)"] & HTTP["HTTP server (later)"]
    TUI & CLI & GPUI & HTTP -- commands --> RT["Balto runtime"]
    RT -- events --> TUI & CLI & GPUI & HTTP
```

## Agent modes

| Mode | What Balto controls |
|------|---------------------|
| Native agent | Everything: loop, context, tools, sessions, permissions, and completion |
| External agent | Only what the external runtime's API exposes: the initial request, coordination, its budgets, and its lifecycle. Not its internal prompt, compaction, or private decisions |

An inference provider returns model responses. An agent runtime (Claude Agent SDK, OpenCode) manages its own prompts, tools, and sessions. Balto works with both, and never promises control over an external runtime that its interface does not give.

## The agent loop

The loop is the core of the harness. Its handling of state is deterministic, even though the model's decisions are not.

```mermaid
flowchart TD
    A[Receive request and configuration] --> B[Load session state]
    B --> C[Build context for this iteration]
    C --> D[Send to the selected provider]
    D --> E{Response}
    E -- tool calls --> F[Validate and run tools<br/>permissions · timeouts · output limits]
    F --> G[Append results to session state]
    G --> C
    E -- final answer --> H[Check completion conditions]
    H --> I[Persist state and return result]
```

The real loop also handles: several tool calls in one response, streaming and partial responses, differences between provider formats, recoverable and unrecoverable errors, limits on iterations, time, and budget, cancellation and timeouts, human approvals, malformed responses and invalid tool calls, checkpoints and resumption, and explicit completion conditions.

## Context Engine

The Context Engine is where most of the value is. It never just concatenates the whole history.

| Context layer | Content |
|---------------|---------|
| System | Core runtime instructions |
| Agent | Role, goals, and behaviour of the agent |
| Project | Architecture, conventions, and rules of the repository |
| Task | Goal, plan, constraints, and progress |
| Conversation | Relevant messages of the session |
| Tool results | The tool results still needed |
| Memory | Persistent information retrieved on demand |

Strategies, all `proposed`: dynamic context assembly, selective file loading (symbols and fragments instead of whole files), semantic compaction, incremental repository indexes, tool result compression that never hides errors, context offloading of large outputs behind references, model routing, provider prompt caching, subagent isolation, and keeping results to avoid rework.

Semantic compaction keeps at least: the original goal, requirements and constraints, technical decisions, plan state, changes already made, known errors and attempted fixes, pending tasks, and whatever is needed to continue. The original history stays retrievable when the summary is not enough.

Each agent and task gets a configurable token budget per context layer, plus a reserved margin for the response. Over-compaction that causes retries and a higher total cost counts as a failure, not a saving.

## Tools and MCP

MCP is first class, both ways:

- **Client:** connect external MCP servers and discover their tools and resources.
- **Server:** expose Balto's own capabilities (agents, sessions, tasks, project context, workflows) to other agents and clients.

Every tool has input and output schemas, validation, a timeout, error handling, permissions, an execution log, an output limit, and cancellation where possible. MCP tools go through the same permission policies as native ones.

## Multi-agent orchestration

Each native agent has its own runtime, session, context, tools, and budget. The orchestrator handles dependencies and coordination, and shares with each agent only the context its task needs. Agent histories are never mixed.

```mermaid
flowchart LR
    I[GitHub issue] --> O[Orchestrator]
    O --> R[Research agent]
    O --> A[Architecture agent]
    O --> IM[Implementation agent]
    O --> T[Test agent]
    O --> RV[Review agent]
    R & A & IM & T & RV --> PR[Verified pull request]
```

The issue-to-pull-request workflow is the first target use case: analyse the repository, plan atomic tasks, implement, run tests, lint and build, review independently, fix, prepare a branch and pull request, and report with evidence and limitations.

## Persistence and events (proposed)

Sessions survive interruptions. Persisted: session identity and configuration, agent state, relevant messages and results, plan and progress, tool calls, events, budgets and usage, checkpoints, and references to external artifacts. The event log must be enough to reconstruct what happened. SQLite is the `proposed` starting point; the final choice is an [open question](open-questions.md).

## Workspace layout

Balto follows DDD and hexagonal architecture. Each bounded context keeps its domain and application layers in a crate with no infrastructure dependencies, and its adapters in separate crates, so Cargo enforces the dependency rule ([ADR-0011](decisions/0011-ddd-and-hexagonal-workspace-layout.md)). The session is the one aggregate of the MVP. Domain events stay internal; `balto-runtime` translates them into the public protocol events.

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

Later contexts (context engine, persistence, cost, orchestrator, external agents, MCP server, HTTP server) get their crates with the phase that needs them.

Libraries of the MVP ([ADR-0010](decisions/0010-core-libraries.md)): Tokio, Reqwest, Serde, Tracing, Ratatui, and `rmcp`; `toml` parses the configuration ([ADR-0021](decisions/0021-toml-crate-for-the-configuration-file.md)). Later, `not decided`: Axum for the HTTP server, SQLx with SQLite for persistence.

## Configuration

`balto-runtime` loads `balto.toml` from `~/.config/balto/` and from the workspace root, merges them table by table with the project winning, and resolves `{env:VAR}` from the environment at start ([ADR-0013](decisions/0013-configuration-file.md)). Keys and rules: [configuration.md](configuration.md).

## Relation to other tools

Balto aims to progressively replace what OpenCode and Gentle AI cover today, once its capabilities are built and validated. Until then they remain the working tools and the reference. Before declaring a replacement, the real workflows in use are inventoried and checked against Balto.

## Success criteria

Balto is not done because it has many connectors or a good-looking interface. It must show: a robust, recoverable loop; relevant, controllable context; several providers; safe tool execution; working MCP; delegation and coordination of agents; enough observability to debug; measurable cost per task; equal or better quality on defined benchmarks; and real development workflows completed end to end.
