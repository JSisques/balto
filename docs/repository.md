# Repository

How the GitHub repository [JSisques/balto](https://github.com/JSisques/balto) is configured.

| Setting | Value |
|---------|-------|
| Visibility | Public ([ADR-0015](decisions/0015-public-repository-dual-licensed.md)) |
| License | MIT OR Apache-2.0: `LICENSE-MIT`, `LICENSE-APACHE` |
| Default branch | `main` |
| Description | Rust runtime and harness for AI agents: agent loop, context engine, tools/MCP, sessions and multi-agent orchestration. |
| Topics | `rust`, `ai-agents`, `agent-harness`, `agent-runtime`, `llm`, `mcp`, `model-context-protocol`, `multi-agent`, `context-engineering` |
| Commits | [Conventional Commits](https://www.conventionalcommits.org/) |
| Releases | release-please on push to `main` ([ADR-0007](decisions/0007-release-please-and-first-version.md)): `release-please-config.json`, `.release-please-manifest.json`, `.github/workflows/release-please.yml`. One version for the workspace, bumped in `Cargo.toml` and `Cargo.lock` ([ADR-0017](decisions/0017-one-version-for-the-whole-workspace.md), [ADR-0019](decisions/0019-release-please-bumps-the-workspace-version-with-toml-updaters.md)) |
| Dependency policy | `deny.toml`: advisories fail the check, allowed licenses `MIT`, `Apache-2.0` and `Unicode-3.0` (for `unicode-ident`, through `serde_derive`), crates.io only ([ADR-0014](decisions/0014-ci-checks-and-branch-protection.md), [ADR-0015](decisions/0015-public-repository-dual-licensed.md)) |
| Secrets | `RELEASE_PLEASE_TOKEN`: fine-grained token, repository `JSisques/balto` only, read and write on contents, pull requests, and issues |
| CI | `.github/workflows/ci.yml` on every pull request and push to `main` ([ADR-0014](decisions/0014-ci-checks-and-branch-protection.md)). Checks: `PR title`, `rustfmt`, `clippy`, `test (ubuntu-latest)`, `test (windows-latest)`, `cargo-deny` |
| Merge | Squash only, PR title as commit title, PR body as commit message, branch deleted after merge |
| Branch protection | `main`: pull request required (0 approvals), every CI check required and up to date with `main`, admins included, no force push or deletion. Applied once the repository went public; while private, GitHub refused it on the free plan (HTTP 403) |

To apply the merge settings:

```sh
gh api -X PATCH repos/JSisques/balto \
  -F allow_squash_merge=true -F allow_merge_commit=false -F allow_rebase_merge=false \
  -F delete_branch_on_merge=true \
  -f squash_merge_commit_title=PR_TITLE -f squash_merge_commit_message=PR_BODY
```

To apply the branch protection, save this as `protection.json`:

```json
{"required_status_checks":{"strict":true,"contexts":["PR title","rustfmt","clippy","test (ubuntu-latest)","test (windows-latest)","cargo-deny"]},"enforce_admins":true,"required_pull_request_reviews":{"required_approving_review_count":0},"restrictions":null}
```

```sh
gh api -X PUT repos/JSisques/balto/branches/main/protection --input protection.json
```

To store the release token after creating it in GitHub (Settings → Developer settings → Fine-grained tokens):

```sh
gh secret set RELEASE_PLEASE_TOKEN --repo JSisques/balto
```

To reapply the description and topics:

```sh
gh repo edit JSisques/balto \
  --description "Rust runtime and harness for AI agents: agent loop, context engine, tools/MCP, sessions and multi-agent orchestration." \
  --add-topic rust,ai-agents,agent-harness,agent-runtime,llm,mcp,model-context-protocol,multi-agent,context-engineering
```
