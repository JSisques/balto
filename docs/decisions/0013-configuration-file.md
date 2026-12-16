# ADR-0013: Configuration file

- **Status:** Accepted (global file location proposed)
- **Date:** 2026-12-16

## Decision

1. Configuration is **TOML**, in a file named `balto.toml`.
2. Two levels:
   - **Global**, for the user. Proposed location: `~/.config/balto/balto.toml` on every platform, Windows included, as OpenCode does with `~/.config/opencode`.
   - **Project**, `balto.toml` at the root of the workspace.

   Both are merged table by table; a key in the project file overrides the same key in the global file.
3. **No secret is ever written in the file.** Values that need one use `{env:VAR}`, resolved from the environment when the runtime starts. A missing variable stops the start with an error that names it. A project `balto.toml` can therefore be committed.
4. Content of the MVP:

```toml
[model]
default = "local/qwen3.6-35b-a3b"   # <provider>/<model id>

[providers.local]
base_url = "http://127.0.0.1:18881/v1"

[limits]
max_iterations = 50

# MCP server over stdio: Balto starts it as a child process
[mcp.github]
command = "github-mcp-server"
args = ["stdio"]
env = { GITHUB_TOKEN = "{env:GITHUB_TOKEN}" }

# MCP server over Streamable HTTP
[mcp.docs]
url = "https://example.com/mcp"
```

## Context

The MVP needs to configure the model server ([ADR-0005](0005-mvp-uses-local-models-only.md)), the iteration limit, and the MCP servers ([ADR-0006](0006-mvp-scope.md)). TOML is the configuration format of the Rust ecosystem (`Cargo.toml`, `rustfmt.toml`) and allows comments.

OpenCode, the main reference, has a global and a project configuration and uses `{env:VAR}` for secrets. The owner already keeps their OpenCode configuration in `~/.config/opencode` on Windows.

## Consequences

- One repository can pin its own MCP servers and model without touching the user's global setup.
- Secrets live only in the environment; the runtime never stores them.
- A second format (JSON) is not supported; tools that generate configuration must write TOML.

## Alternatives rejected

| Alternative | Why not |
|-------------|---------|
| JSON or JSONC, as OpenCode | Unusual in Rust tooling; plain JSON has no comments |
| YAML | Indentation-sensitive and ambiguous typing; no advantage for this content |
| Secrets in the file | A committed project file would leak them |
| Platform-specific global paths (`%APPDATA%` on Windows) | Different documentation per platform; the owner's tools already use `~/.config` |
