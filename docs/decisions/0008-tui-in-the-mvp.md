# ADR-0008: The MVP includes the TUI

- **Status:** Accepted (non-interactive CLI mode proposed)
- **Date:** 2026-12-16
- **Amends:** [ADR-0004](0004-layered-runtime-with-native-and-external-agents.md) (interfaces after the runtime), [ADR-0006](0006-mvp-scope.md) (MVP interface)

## Decision

1. The MVP ships a **TUI** as its interactive interface, instead of a line-based REPL.
2. The TUI is a client of the runtime, not part of it. It drives the runtime through the same contract any other interface would use, and renders the runtime's events: streamed model output, tool calls and their results, approval requests, and errors. The runtime crate has no dependency on the TUI.
3. Proposed: the CLI keeps a **non-interactive mode** that runs one task and prints the result, for scripts, tests, and benchmarks.

## Context

[ADR-0004](0004-layered-runtime-with-native-and-external-agents.md) put every interface after the runtime was validated, and [ADR-0006](0006-mvp-scope.md) gave the MVP a plain terminal REPL. The owner wants the MVP to be used day to day, and a REPL is not comfortable enough for that: approvals, streamed output, and tool results need their own space on screen.

The layer split of ADR-0004 still holds. Only its ordering changes: one interface is built together with the runtime.

## Consequences

- The runtime's event model must be designed in the MVP, since the TUI depends on it. This brings forward the "state and event model" [open question](../open-questions.md).
- More work before `v0.1.0`: layout, input handling, async rendering while the model streams, and approval dialogs.
- The TUI must not hide the runtime's failures; without the non-interactive mode, the runtime could only be tested through the TUI.

## Alternatives rejected

| Alternative | Why not |
|-------------|---------|
| REPL in the MVP, TUI later | Not comfortable enough to use the MVP for real work |
| TUI wired directly into the loop | Breaks the layer split; no other interface could reuse the runtime |
