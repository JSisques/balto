# Documentation

Everything about Balto is documented here. If it is not in `docs/`, it does not officially exist.

## Where to find what

| Document | Read it when you want to know |
|----------|-------------------------------|
| [architecture.md](architecture.md) | How the pieces fit together and how an agent run flows through them |
| [configuration.md](configuration.md) | Where `balto.toml` lives, how the files merge, and every key |
| [repository.md](repository.md) | How this GitHub repository is configured |
| [ROADMAP.md](../ROADMAP.md) | What is built next, phase by phase |
| [open-questions.md](open-questions.md) | What is still undecided |
| [decisions/](decisions/README.md) | Why each decision was made (Architecture Decision Records) |

## Documentation policy

**Every change ships with its documentation in the same pull request.** A change without documentation is incomplete and must not be merged.

| When you... | Document it in |
|-------------|----------------|
| Make or change an architectural decision | A new ADR in [`decisions/`](decisions/README.md) |
| Add, change, or remove a crate, layer, or public contract | [`architecture.md`](architecture.md) |
| Change GitHub settings, CI, or branch protection | [`repository.md`](repository.md) |
| Plan a phase, or finish one | [`ROADMAP.md`](../ROADMAP.md): add the phase with its ADRs and issues when planned, remove it once shipped and checked |
| Resolve an open question | Remove it from [`open-questions.md`](open-questions.md) and link the ADR that answers it |
| Add a manual step of any kind | The document of the area it belongs to, as exact commands |

### Rules

- **Accepted ADRs are never edited.** To change a decision, write a new ADR that supersedes the old one and update the old one's status line only.
- **Manual steps are written as commands**, never as descriptions. If a step cannot be scripted, its exact procedure is documented.
- **Recommendations are not decisions.** An ADR that was proposed but not explicitly confirmed stays `Proposed` until it is.
- **Partly proposed ADRs.** When the proposed part is confirmed, only the status line changes. When it is rejected, a new ADR supersedes it.
- **Documentation is in English.**
- **Diagrams are Mermaid, inside the Markdown** ([ADR-0003](decisions/0003-documentation-and-adrs.md)). A change that alters what a diagram shows updates the diagram in the same pull request. Undecided parts are labelled `proposed` or `not decided`.
