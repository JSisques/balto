# ADR-0003: Documentation in `docs/`, decisions as ADRs, diagrams in Mermaid

- **Status:** Accepted
- **Date:** 2026-12-16

## Decision

- Everything about Balto is documented in `docs/`, following the policy in [docs/README.md](../README.md).
- Every architectural decision is an ADR in `docs/decisions/`, numbered, never edited once accepted.
- Undecided topics live in [open-questions.md](../open-questions.md) until an ADR answers them.
- Diagrams are Mermaid, inside the Markdown.
- Documentation is in English.

## Context

Balto starts as a design with many open decisions. Without a record, the reasons behind each choice are lost, and the same discussions repeat. The same documentation model already works in the owner's homelab repository.

Mermaid renders on GitHub, is reviewed as text in pull requests, and needs no external tool or binary image.

## Consequences

- Every pull request carries its documentation; a change without it is incomplete.
- Changing a decision costs a new ADR, which keeps the history readable.
- Mermaid limits how diagrams look; layout control is weaker than a drawing tool.

## Alternatives rejected

| Alternative | Why not |
|-------------|---------|
| A wiki | Lives outside the pull request, so it drifts from the code |
| Decisions only in issues or commit messages | Hard to find, no single index, no status |
| Image diagrams (draw.io, Excalidraw) | Not reviewable as text, go stale |
