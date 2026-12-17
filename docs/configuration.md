# Configuration

Balto reads its configuration from `balto.toml` ([ADR-0013](decisions/0013-configuration-file.md)). `balto-runtime` loads it with `balto_runtime::config::load` ([ADR-0021](decisions/0021-toml-crate-for-the-configuration-file.md)).

## Files

| Level | Path |
|-------|------|
| Global | `~/.config/balto/balto.toml`, on every platform. On Windows, `~` is `%USERPROFILE%`, for example `C:\Users\<user>\.config\balto\balto.toml` |
| Project | `balto.toml` at the root of the workspace |

Either file may be missing. Create the global file:

```sh
mkdir -p ~/.config/balto && touch ~/.config/balto/balto.toml
```

```powershell
New-Item -ItemType File -Force "$HOME\.config\balto\balto.toml"
```

## How the files combine

```mermaid
flowchart LR
    G[Global balto.toml] --> M[Merge table by table<br/>project key wins]
    P[Project balto.toml] --> M
    M --> E["Resolve {env:VAR}"]
    E --> V[Check keys and types]
    V --> C[Configuration]
```

1. **Merge.** Tables are merged key by key, at every depth; any other value in the project file replaces the global one. A project that sets only `[limits] max_iterations` keeps the global `[model]`, providers, and MCP servers. Arrays are replaced whole, not concatenated.
2. **Environment.** Every `{env:VAR}` inside a string is replaced by the value of the environment variable `VAR`, when the runtime starts. It can be the whole value or part of it (`"Bearer {env:TOKEN}"`). Only values left after the merge are resolved, so a global reference overridden by the project does not need its variable. A variable that is not set stops the start with an error that names it and the key that uses it.
3. **Checks.** An unknown key, a wrong type, or an MCP server that is neither stdio nor HTTP stops the start.

Never write a secret in either file; use `{env:VAR}`. A project `balto.toml` can then be committed.

## Keys

| Key | Type | Default | Meaning |
|-----|------|---------|---------|
| `[model] default` | string | none | Model of new sessions, as `<provider>/<model id>` |
| `[providers.<name>] base_url` | string | none | Base URL of an OpenAI-compatible API ([ADR-0005](decisions/0005-mvp-uses-local-models-only.md)) |
| `[limits] max_iterations` | integer | `50` | Maximum model iterations of one run |
| `[mcp.<name>] command` | string | none | Executable of an MCP server over stdio, started as a child process |
| `[mcp.<name>] args` | array of strings | `[]` | Arguments of `command` |
| `[mcp.<name>] env` | table of strings | `{}` | Extra environment variables of `command` |
| `[mcp.<name>] url` | string | none | Address of an MCP server over Streamable HTTP |

An MCP server sets either `command` (with optional `args` and `env`) or `url`, never both. Because tables merge key by key, a project cannot switch a global stdio server to HTTP under the same name; give it another name.

## Example with every key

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

## Errors

| Problem | Message |
|---------|---------|
| Invalid TOML | `<path>:<line>: invalid TOML: <reason>` |
| Unset variable | ``environment variable `GITHUB_TOKEN` is not set; `mcp.github.env.GITHUB_TOKEN` in balto.toml needs it`` |
| Unknown key, wrong type, wrong MCP server | `invalid balto.toml: <reason>` |
| Unreadable file | `cannot read <path>: <reason>` |
