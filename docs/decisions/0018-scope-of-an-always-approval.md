# ADR-0018: Scope of an "always" approval

- **Status:** Accepted
- **Date:** 2026-12-16
- **Supersedes:** the proposed scope of `AlwaysThisSession` in [ADR-0012](0012-protocol-commands-and-events.md)

## Decision

An approval can be given once, or "always in this session". This ADR decides what "always" covers. It never outlives the session.

### Shell commands: an editable pattern

1. The approval dialog proposes a pattern made of the **program and its subcommand**, followed by `*`: approving `cargo test -p balto-session` proposes `cargo test *`, which covers any `cargo test`, but not `cargo build` or `git push`.
2. The user can **widen or narrow** the pattern before accepting it, for example to `cargo *` or to the exact command.
3. **Chained commands are split** (`&&`, `||`, `;`, `|`, new lines, `$(…)`, backticks). Each part must match an approved pattern; if one does not, the whole command is asked again. A command that cannot be split with certainty is always asked.

### File writes: the workspace

4. "Always" for a file-writing tool covers **any path inside the workspace**.
5. A write **outside the workspace** is always asked, and the "always" option is not offered for it. Paths are resolved (including `..` and symbolic links) before deciding whether they are inside.

### Protocol

6. `ApprovalRequested` gains the scope "always" would cover, or none when "always" is not offered. `ReplyApproval` with `AlwaysThisSession` carries the scope the user accepted, possibly edited. Both are additions, compatible under [ADR-0012](0012-protocol-commands-and-events.md).

## Context

Without "always", every repeated command needs its own approval. ADR-0012 proposed covering only the exact command line; the owner rejected it, because any change of argument asks again.

Covering the whole shell would hand the model the terminal with one click; a model can be wrong, hallucinate, or follow instructions injected through a file it reads. A program-and-subcommand pattern keeps "always" useful while leaving dangerous commands, such as `git push` or `rm`, behind their own question. Without splitting chained commands, `cargo test && curl … | sh` would pass as a `cargo test`.

Writes inside the workspace show up in `git diff` and can be undone with Git; writes outside it (`~/.ssh`, `~/.config`) cannot, so they always need an explicit answer.

## Consequences

- The runtime needs a shell command splitter for the shells it runs, at least PowerShell on Windows and a POSIX shell on Linux and macOS. When in doubt, it asks.
- "Always" is per session and in memory; persistent rules in `balto.toml` are a later decision.
- An untracked file overwritten inside the workspace cannot be recovered with Git. Accepted for the MVP.

## Alternatives rejected

| Alternative | Why not |
|-------------|---------|
| Shell: the exact command line only | Any change of argument asks again; rejected by the owner |
| Shell: the whole shell | One click hands the model the terminal |
| Shell: a fixed program-and-subcommand pattern, not editable | The user cannot widen it to `cargo *` or narrow it when it matters |
| Files: only the approved file | Asks for every new file the agent creates |
| Files: an editable folder pattern | Friction for little safety; inside the workspace, Git already undoes it |
