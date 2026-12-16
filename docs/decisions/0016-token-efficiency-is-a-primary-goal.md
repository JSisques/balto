# ADR-0016: Token efficiency is a primary goal

- **Status:** Accepted (MVP measurement proposed)
- **Date:** 2026-12-16

## Decision

1. **Using as few tokens as possible, without lowering the quality of the result, is a primary goal of Balto** and one of the reasons it exists. It is not a later optimization.
2. Efficiency is **measured, not claimed**. The metric that matters is tokens (and cost) **per task completed correctly**: saving tokens in a way that causes retries or wrong results is a loss.
3. The strategies are decided later, each through its own ADR, from measurements. The candidates are listed in [architecture.md](../architecture.md#context-engine).
4. Proposed: the MVP **measures before it optimizes**. Every turn records the tokens it sent and received, and how much of the context each part took (system prompt, tool definitions, history, tool results), so the first optimizations start from a baseline.

## Context

The owner's daily tools, OpenCode and Claude Code, use up tokens very fast. With cloud models that is money; with local models it is latency and the context window, which fills up and forces compaction or failure.

Where the tokens go has not been measured yet. The suspects, to be confirmed with data: long system prompts, the definitions of every connected MCP tool sent on every request, whole files read where a fragment would do, large tool outputs kept in the history, and the whole history resent on every iteration.

The original design already listed efficiency as a principle. This ADR raises it to a primary goal, so that every design decision weighs its token cost.

## Consequences

- Every new feature states its effect on the tokens of a task.
- The context engine (roadmap phase 3) becomes the core of the project, not an add-on.
- Benchmarks against OpenCode and Claude Code on the same tasks are needed to prove the goal; their design is an [open question](../open-questions.md).
- The MVP pays a small cost to record per-turn usage, but without it no later optimization can be proven.

## Alternatives rejected

| Alternative | Why not |
|-------------|---------|
| Optimize later, once the agent works | The loop, protocol, and tool design would be built without the data or the hooks to measure them |
| Fixed per-request token caps as the main tool | Cuts context blindly; the goal is per task, not per request |
