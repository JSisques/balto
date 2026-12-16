# Repository

How the GitHub repository [JSisques/balto](https://github.com/JSisques/balto) is configured.

| Setting | Value |
|---------|-------|
| Visibility | Private |
| Default branch | `main` |
| Description | Rust runtime and harness for AI agents: agent loop, context engine, tools/MCP, sessions and multi-agent orchestration. |
| Topics | `rust`, `ai-agents`, `agent-harness`, `agent-runtime`, `llm`, `mcp`, `model-context-protocol`, `multi-agent`, `context-engineering` |
| Commits | [Conventional Commits](https://www.conventionalcommits.org/) |
| Releases | release-please on push to `main` ([ADR-0007](decisions/0007-release-please-and-first-version.md)): `release-please-config.json`, `.release-please-manifest.json`, `.github/workflows/release-please.yml` |
| Secrets | `RELEASE_PLEASE_TOKEN`: fine-grained token, repository `JSisques/balto` only, read and write on contents, pull requests, and issues |

Not configured yet: CI, branch protection, merge strategy.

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
