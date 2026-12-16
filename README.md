# Balto

Rust runtime and harness for AI agents: agent loop, context engine, tools/MCP, sessions and multi-agent orchestration.

> Status: design. Nothing is built yet. Next step: [define the MVP](ROADMAP.md).

## What it is

Infrastructure to create, run, observe, and coordinate AI agents, software engineering agents first. Balto owns the agent loop, decides what context the model sees on each iteration, runs tools behind explicit permissions, keeps sessions that survive interruptions, and coordinates several agents with isolated contexts.

It works with cloud and local models directly, and with external agent runtimes through their APIs ([ADR-0004](docs/decisions/0004-layered-runtime-with-native-and-external-agents.md)).

## Principles

| Principle | Meaning |
|-----------|---------|
| Control | The runtime owns the loop, state, context, and tools of its agents |
| Efficiency | A primary goal: as few tokens as possible per task completed correctly, measured, not claimed ([ADR-0016](docs/decisions/0016-token-efficiency-is-a-primary-goal.md)) |
| Provider agnostic | No dependency on one provider, model, or runtime |
| Observability | Every call, token, cost, and event is recorded |
| Recoverability | Runs can be paused, cancelled, and resumed |
| Security | Explicit permissions; a model never widens its own |

## Documentation

Start at [docs/README.md](docs/README.md): [architecture](docs/architecture.md), [decisions](docs/decisions/README.md), [open questions](docs/open-questions.md), and the [roadmap](ROADMAP.md).

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT), at your option. Unless you explicitly state otherwise, any contribution you submit for inclusion in Balto is dual-licensed as above, without any additional terms or conditions.

## Name

A harness is what a sled dog wears. The human is the musher, the orchestrator is the lead dog, and each agent pulls with its own context. Balto led the final leg of the 1925 serum run to Nome ([ADR-0001](docs/decisions/0001-project-name-balto.md)).
