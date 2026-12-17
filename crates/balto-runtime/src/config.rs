//! Configuration: `balto.toml` from the global and the project file (ADR-0013).
//!
//! The global file is `~/.config/balto/balto.toml` on every platform; the project file is
//! `balto.toml` at the root of the workspace. Both are merged table by table, with the
//! project winning, and `{env:VAR}` references are resolved after the merge.

use std::collections::BTreeMap;
use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use toml::{Table, Value};

/// File name of both configuration files.
pub const FILE_NAME: &str = "balto.toml";

/// Iteration limit when no file sets `[limits] max_iterations`.
pub const DEFAULT_MAX_ITERATIONS: u32 = 50;

/// The merged, resolved configuration.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub model: ModelConfig,
    pub providers: BTreeMap<String, ProviderConfig>,
    pub limits: LimitsConfig,
    #[serde(deserialize_with = "deserialize_mcp")]
    pub mcp: BTreeMap<String, McpServerConfig>,
}

/// Deserializes `[mcp.*]`, naming the server in the error so the user can find it.
fn deserialize_mcp<'de, D>(deserializer: D) -> Result<BTreeMap<String, McpServerConfig>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    BTreeMap::<String, RawMcpServer>::deserialize(deserializer)?
        .into_iter()
        .map(|(name, raw)| match McpServerConfig::try_from(raw) {
            Ok(server) => Ok((name, server)),
            Err(reason) => Err(serde::de::Error::custom(format!("`mcp.{name}` {reason}"))),
        })
        .collect()
}

/// `[model]`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ModelConfig {
    /// `<provider>/<model id>`, for example `local/qwen3.6-35b-a3b`.
    pub default: Option<String>,
}

/// `[providers.<name>]`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProviderConfig {
    /// Base URL of an OpenAI-compatible API, for example `http://127.0.0.1:18881/v1`.
    pub base_url: String,
}

/// `[limits]`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct LimitsConfig {
    /// Maximum model iterations of one run.
    pub max_iterations: u32,
}

impl Default for LimitsConfig {
    fn default() -> Self {
        Self {
            max_iterations: DEFAULT_MAX_ITERATIONS,
        }
    }
}

/// `[mcp.<name>]`: an MCP server, over stdio or Streamable HTTP.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum McpServerConfig {
    /// Started by Balto as a child process.
    Stdio {
        command: String,
        args: Vec<String>,
        env: BTreeMap<String, String>,
    },
    /// Reached over Streamable HTTP.
    Http { url: String },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawMcpServer {
    command: Option<String>,
    args: Option<Vec<String>>,
    env: Option<BTreeMap<String, String>>,
    url: Option<String>,
}

impl TryFrom<RawMcpServer> for McpServerConfig {
    type Error = String;

    fn try_from(raw: RawMcpServer) -> Result<Self, Self::Error> {
        match (raw.command, raw.url) {
            (Some(command), None) => Ok(Self::Stdio {
                command,
                args: raw.args.unwrap_or_default(),
                env: raw.env.unwrap_or_default(),
            }),
            (None, Some(url)) if raw.args.is_none() && raw.env.is_none() => Ok(Self::Http { url }),
            (None, Some(_)) => {
                Err("`args` and `env` apply only to a stdio server (`command`)".into())
            }
            (Some(_), Some(_)) => Err("sets both `command` and `url`; use one".into()),
            (None, None) => Err("needs either `command` (stdio) or `url` (Streamable HTTP)".into()),
        }
    }
}

/// Why the configuration could not be loaded.
#[derive(Debug)]
pub enum ConfigError {
    /// A file exists but could not be read.
    Read { path: PathBuf, source: io::Error },
    /// A file is not valid TOML.
    Parse {
        path: PathBuf,
        line: usize,
        message: String,
    },
    /// A `{env:VAR}` reference names a variable that is not set.
    MissingEnvVar { name: String, key: String },
    /// The merged configuration has a wrong key, type, or combination.
    Invalid { message: String },
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Read { path, source } => write!(f, "cannot read {}: {source}", path.display()),
            Self::Parse {
                path,
                line,
                message,
            } => write!(f, "{}:{line}: invalid TOML: {message}", path.display()),
            Self::MissingEnvVar { name, key } => write!(
                f,
                "environment variable `{name}` is not set; `{key}` in {FILE_NAME} needs it"
            ),
            Self::Invalid { message } => write!(f, "invalid {FILE_NAME}: {message}"),
        }
    }
}

impl std::error::Error for ConfigError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Read { source, .. } => Some(source),
            _ => None,
        }
    }
}

/// `~/.config/balto/balto.toml`, the same on every platform, or `None` without a home directory.
pub fn global_config_path() -> Option<PathBuf> {
    std::env::home_dir().map(|home| home.join(".config").join("balto").join(FILE_NAME))
}

/// `<workspace>/balto.toml`.
pub fn project_config_path(workspace: &Path) -> PathBuf {
    workspace.join(FILE_NAME)
}

/// Loads the configuration of `workspace`, from the real global file and environment.
pub fn load(workspace: &Path) -> Result<Config, ConfigError> {
    load_from(global_config_path().as_deref(), workspace, |name| {
        std::env::var(name).ok()
    })
}

/// Loads the configuration from an explicit global file and environment lookup.
///
/// A missing file counts as empty. Defaults fill whatever neither file sets.
pub fn load_from(
    global: Option<&Path>,
    workspace: &Path,
    env: impl Fn(&str) -> Option<String>,
) -> Result<Config, ConfigError> {
    let mut merged = match global {
        Some(path) => read_table(path)?,
        None => Table::new(),
    };
    merge(&mut merged, read_table(&project_config_path(workspace))?);

    let mut root = Value::Table(merged);
    resolve_env(&mut root, &mut String::new(), &env)?;

    root.try_into::<Config>()
        .map_err(|error| ConfigError::Invalid {
            message: error.message().trim().to_string(),
        })
}

fn read_table(path: &Path) -> Result<Table, ConfigError> {
    let contents = match std::fs::read_to_string(path) {
        Ok(contents) => contents,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Table::new()),
        Err(source) => {
            return Err(ConfigError::Read {
                path: path.to_path_buf(),
                source,
            });
        }
    };
    toml::from_str::<Table>(&contents).map_err(|error| ConfigError::Parse {
        path: path.to_path_buf(),
        line: error
            .span()
            .map_or(1, |span| line_of(&contents, span.start)),
        message: error.message().trim().to_string(),
    })
}

/// 1-based line of the byte `offset` in `text`.
fn line_of(text: &str, offset: usize) -> usize {
    let end = offset.min(text.len());
    text.as_bytes()[..end]
        .iter()
        .filter(|&&b| b == b'\n')
        .count()
        + 1
}

/// Merges `overlay` into `base`: tables merge key by key, any other value replaces.
fn merge(base: &mut Table, overlay: Table) {
    for (key, value) in overlay {
        match (base.get_mut(&key), value) {
            (Some(Value::Table(base_table)), Value::Table(overlay_table)) => {
                merge(base_table, overlay_table);
            }
            (_, value) => {
                base.insert(key, value);
            }
        }
    }
}

/// Replaces every `{env:VAR}` in the string values under `value`; `key` is its dotted path.
fn resolve_env(
    value: &mut Value,
    key: &mut String,
    env: &impl Fn(&str) -> Option<String>,
) -> Result<(), ConfigError> {
    match value {
        Value::String(text) => *text = substitute(text, key, env)?,
        Value::Array(items) => {
            for item in items {
                resolve_env(item, key, env)?;
            }
        }
        Value::Table(table) => {
            for (name, item) in table.iter_mut() {
                let parent_len = key.len();
                if !key.is_empty() {
                    key.push('.');
                }
                key.push_str(name);
                resolve_env(item, key, env)?;
                key.truncate(parent_len);
            }
        }
        _ => {}
    }
    Ok(())
}

fn substitute(
    text: &str,
    key: &str,
    env: &impl Fn(&str) -> Option<String>,
) -> Result<String, ConfigError> {
    const OPEN: &str = "{env:";
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find(OPEN) {
        let after = &rest[start + OPEN.len()..];
        let Some(end) = after.find('}').filter(|&end| end > 0) else {
            break;
        };
        let name = &after[..end];
        let resolved = env(name).ok_or_else(|| ConfigError::MissingEnvVar {
            name: name.to_string(),
            key: key.to_string(),
        })?;
        out.push_str(&rest[..start]);
        out.push_str(&resolved);
        rest = &after[end + 1..];
    }
    out.push_str(rest);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_of_counts_from_one() {
        assert_eq!(line_of("a\nb\nc", 0), 1);
        assert_eq!(line_of("a\nb\nc", 2), 2);
        assert_eq!(line_of("a\nb\nc", 4), 3);
    }

    #[test]
    fn text_without_a_closed_reference_stays_literal() {
        let none = |_: &str| None;
        assert_eq!(substitute("{env:", "k", &none).unwrap(), "{env:");
        assert_eq!(substitute("{env:}", "k", &none).unwrap(), "{env:}");
        assert_eq!(substitute("plain", "k", &none).unwrap(), "plain");
    }
}
