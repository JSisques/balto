//! Loading of `balto.toml` from the global and the project file (ADR-0013).

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use balto_runtime::config::{self, Config, ConfigError, McpServerConfig};

/// A fresh directory under the system temporary directory, removed on drop.
struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!(
            "balto-config-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    fn write(&self, name: &str, contents: &str) -> PathBuf {
        let path = name
            .split('/')
            .fold(self.0.clone(), |path, part| path.join(part));
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, contents).unwrap();
        path
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn no_env(_: &str) -> Option<String> {
    None
}

fn load(global: &Path, workspace: &Path) -> Result<Config, ConfigError> {
    config::load_from(Some(global), workspace, no_env)
}

#[test]
fn project_key_overrides_global_key_and_other_global_keys_survive() {
    let scratch = Scratch::new();
    let global = scratch.write(
        "global/balto.toml",
        r#"
[model]
default = "local/global-model"

[providers.local]
base_url = "http://127.0.0.1:18881/v1"

[limits]
max_iterations = 50

[mcp.docs]
url = "https://example.com/mcp"
"#,
    );
    let workspace = scratch.0.join("workspace");
    scratch.write(
        "workspace/balto.toml",
        r#"
[model]
default = "local/project-model"

[limits]
max_iterations = 10
"#,
    );

    let config = load(&global, &workspace).unwrap();

    assert_eq!(config.model.default.as_deref(), Some("local/project-model"));
    assert_eq!(config.limits.max_iterations, 10);
    assert_eq!(
        config.providers["local"].base_url,
        "http://127.0.0.1:18881/v1"
    );
    assert_eq!(
        config.mcp["docs"],
        McpServerConfig::Http {
            url: "https://example.com/mcp".into()
        }
    );
}

#[test]
fn nested_tables_merge_key_by_key() {
    let scratch = Scratch::new();
    let global = scratch.write(
        "global/balto.toml",
        r#"
[mcp.github]
command = "github-mcp-server"
args = ["stdio"]
env = { A = "global-a", B = "global-b" }
"#,
    );
    let workspace = scratch.0.join("workspace");
    scratch.write(
        "workspace/balto.toml",
        r#"
[mcp.github]
env = { B = "project-b" }
"#,
    );

    let config = load(&global, &workspace).unwrap();

    let McpServerConfig::Stdio { command, args, env } = &config.mcp["github"] else {
        panic!("expected a stdio server");
    };
    assert_eq!(command, "github-mcp-server");
    assert_eq!(args, &["stdio"]);
    assert_eq!(env["A"], "global-a");
    assert_eq!(env["B"], "project-b");
}

#[test]
fn env_reference_resolves_from_the_environment() {
    let scratch = Scratch::new();
    let workspace = scratch.0.join("workspace");
    scratch.write(
        "workspace/balto.toml",
        r#"
[mcp.github]
command = "github-mcp-server"
args = ["stdio"]
env = { GITHUB_TOKEN = "{env:GITHUB_TOKEN}" }

[mcp.remote]
url = "https://{env:MCP_HOST}/mcp"
"#,
    );
    let env = |name: &str| match name {
        "GITHUB_TOKEN" => Some("ghp_secret".to_string()),
        "MCP_HOST" => Some("example.com".to_string()),
        _ => None,
    };

    let config = config::load_from(None, &workspace, env).unwrap();

    let McpServerConfig::Stdio { env, .. } = &config.mcp["github"] else {
        panic!("expected a stdio server");
    };
    assert_eq!(env["GITHUB_TOKEN"], "ghp_secret");
    assert_eq!(
        config.mcp["remote"],
        McpServerConfig::Http {
            url: "https://example.com/mcp".into()
        }
    );
}

#[test]
fn unset_env_variable_fails_with_an_error_that_names_it() {
    let scratch = Scratch::new();
    let workspace = scratch.0.join("workspace");
    scratch.write(
        "workspace/balto.toml",
        r#"
[mcp.github]
command = "github-mcp-server"
env = { GITHUB_TOKEN = "{env:GITHUB_TOKEN}" }
"#,
    );

    let error = config::load_from(None, &workspace, no_env).unwrap_err();

    match &error {
        ConfigError::MissingEnvVar { name, key } => {
            assert_eq!(name, "GITHUB_TOKEN");
            assert_eq!(key, "mcp.github.env.GITHUB_TOKEN");
        }
        other => panic!("unexpected error: {other:?}"),
    }
    assert!(error.to_string().contains("GITHUB_TOKEN"), "{error}");
}

#[test]
fn env_reference_overridden_by_the_project_is_not_required() {
    let scratch = Scratch::new();
    let global = scratch.write(
        "global/balto.toml",
        r#"
[providers.local]
base_url = "{env:BALTO_UNSET_URL}"
"#,
    );
    let workspace = scratch.0.join("workspace");
    scratch.write(
        "workspace/balto.toml",
        r#"
[providers.local]
base_url = "http://127.0.0.1:8080/v1"
"#,
    );

    let config = load(&global, &workspace).unwrap();

    assert_eq!(
        config.providers["local"].base_url,
        "http://127.0.0.1:8080/v1"
    );
}

#[test]
fn invalid_toml_fails_with_the_file_path_and_the_line() {
    let scratch = Scratch::new();
    let workspace = scratch.0.join("workspace");
    let project = scratch.write(
        "workspace/balto.toml",
        "[model]\ndefault = \"local/qwen\"\n\n[limits\nmax_iterations = 5\n",
    );

    let error = config::load_from(None, &workspace, no_env).unwrap_err();

    match &error {
        ConfigError::Parse { path, line, .. } => {
            assert_eq!(path, &project);
            assert_eq!(*line, 4);
        }
        other => panic!("unexpected error: {other:?}"),
    }
    let message = error.to_string();
    assert!(
        message.contains(&project.display().to_string()),
        "{message}"
    );
    assert!(message.contains(":4:"), "{message}");
}

#[test]
fn missing_files_give_the_defaults() {
    let scratch = Scratch::new();
    let global = scratch.0.join("global/balto.toml");
    let workspace = scratch.0.join("workspace");

    let config = load(&global, &workspace).unwrap();

    assert_eq!(config, Config::default());
    assert_eq!(config.model.default, None);
    assert_eq!(config.limits.max_iterations, 50);
    assert!(config.providers.is_empty());
    assert!(config.mcp.is_empty());
}

#[test]
fn mcp_server_with_both_command_and_url_is_rejected() {
    let scratch = Scratch::new();
    let workspace = scratch.0.join("workspace");
    scratch.write(
        "workspace/balto.toml",
        r#"
[mcp.github]
command = "github-mcp-server"
url = "https://example.com/mcp"
"#,
    );

    let error = config::load_from(None, &workspace, no_env).unwrap_err();

    assert!(matches!(error, ConfigError::Invalid { .. }), "{error:?}");
    assert!(error.to_string().contains("mcp.github"), "{error}");
}

#[test]
fn unknown_key_is_rejected() {
    let scratch = Scratch::new();
    let workspace = scratch.0.join("workspace");
    scratch.write("workspace/balto.toml", "[limits]\nmax_iteration = 5\n");

    let error = config::load_from(None, &workspace, no_env).unwrap_err();

    assert!(matches!(error, ConfigError::Invalid { .. }), "{error:?}");
    assert!(error.to_string().contains("max_iteration"), "{error}");
}

#[test]
fn partial_and_repeated_env_references_resolve_once() {
    let scratch = Scratch::new();
    let workspace = scratch.0.join("workspace");
    scratch.write(
        "workspace/balto.toml",
        "[providers.local]\nbase_url = \"http://{env:T}:{env:T}/v1\"\n",
    );
    let env = |name: &str| match name {
        "T" => Some("{env:Z}".to_string()),
        _ => None,
    };

    let config = config::load_from(None, &workspace, env).unwrap();

    assert_eq!(
        config.providers["local"].base_url,
        "http://{env:Z}:{env:Z}/v1"
    );
}

#[test]
fn invalid_global_toml_with_crlf_reports_the_global_path_and_line() {
    let scratch = Scratch::new();
    let global = scratch.write(
        "global/balto.toml",
        "[limits]\r\nmax_iterations = 5\r\nmax_iterations = 6\r\n",
    );
    let workspace = scratch.0.join("workspace");

    let error = load(&global, &workspace).unwrap_err();

    match &error {
        ConfigError::Parse { path, line, .. } => {
            assert_eq!(path, &global);
            assert_eq!(*line, 3);
        }
        other => panic!("unexpected error: {other:?}"),
    }
}

#[test]
fn documented_example_loads() {
    let doc = include_str!("../../../docs/configuration.md");
    let start = doc.find("```toml\n").expect("toml example") + "```toml\n".len();
    let example = &doc[start..start + doc[start..].find("```").unwrap()];
    let scratch = Scratch::new();
    let workspace = scratch.0.join("workspace");
    scratch.write("workspace/balto.toml", example);
    let env = |name: &str| (name == "GITHUB_TOKEN").then(|| "ghp_secret".to_string());

    let config = config::load_from(None, &workspace, env).unwrap();

    assert_eq!(
        config.model.default.as_deref(),
        Some("local/qwen3.6-35b-a3b")
    );
    assert_eq!(config.limits.max_iterations, 50);
    assert_eq!(
        config.providers["local"].base_url,
        "http://127.0.0.1:18881/v1"
    );
    assert!(matches!(
        config.mcp["github"],
        McpServerConfig::Stdio { .. }
    ));
    assert!(matches!(config.mcp["docs"], McpServerConfig::Http { .. }));
}

#[test]
fn global_path_is_under_the_home_config_directory() {
    let path = config::global_config_path().expect("home directory");

    assert!(
        path.ends_with(Path::new(".config").join("balto").join("balto.toml")),
        "{}",
        path.display()
    );
}
