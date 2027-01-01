use std::fmt;
use std::path::{Path, PathBuf};
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::{Error, Result};

/// Project configuration, loaded from `smart-doc.toml`
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Config {
    /// Project name, used in document titles and output file names
    pub project_name: String,
    /// Source root directories; relative paths are resolved against the directory of the config file
    pub source_roots: Vec<PathBuf>,
    /// Web framework kind
    pub framework: FrameworkKind,
    /// Base URL used when building request URLs in Postman/docs; falls back to `server_url` when empty
    pub base_url: String,
    /// Server address, e.g. `http://localhost:8080`
    pub server_url: String,
    /// Output directory
    pub output_dir: PathBuf,
    /// Output formats to generate
    pub formats: Vec<OutputFormat>,
    /// Mock / example data settings
    pub mock: MockConfig,
    /// Path fragments to exclude (e.g. `"tests"`, `"generated"`)
    pub exclude: Vec<String>,
    /// Global request headers applied to every endpoint (mirrors smart-doc's `requestHeaders`)
    pub request_headers: Vec<HeaderConfig>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            project_name: "smart-doc".to_string(),
            source_roots: vec![PathBuf::from("src")],
            framework: FrameworkKind::Auto,
            base_url: String::new(),
            server_url: "http://localhost:8080".to_string(),
            output_dir: PathBuf::from("target/smart-doc"),
            formats: vec![OutputFormat::Markdown, OutputFormat::OpenApi],
            mock: MockConfig::default(),
            exclude: Vec::new(),
            request_headers: Vec::new(),
        }
    }
}

impl Config {
    /// Load configuration from a TOML file; relative source roots are resolved
    /// against the directory containing the config file
    pub fn load(path: &Path) -> Result<Self> {
        let text = std::fs::read_to_string(path).map_err(|e| {
            Error::Config(format!(
                "failed to read config file {}: {e}",
                path.display()
            ))
        })?;
        let mut config: Config = toml::from_str(&text).map_err(|e| {
            Error::Config(format!(
                "failed to parse config file {}: {e}",
                path.display()
            ))
        })?;
        if let Some(base) = path.parent() {
            if !base.as_os_str().is_empty() {
                for root in &mut config.source_roots {
                    if root.is_relative() {
                        *root = base.join(&*root);
                    }
                }
            }
        }
        Ok(config)
    }

    /// Parse configuration from a TOML string
    pub fn from_toml(text: &str) -> Result<Self> {
        toml::from_str(text).map_err(|e| Error::Config(format!("failed to parse config: {e}")))
    }
}

/// Supported web frameworks
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum FrameworkKind {
    /// Auto-detect (try all built-in adapters in turn)
    #[default]
    Auto,
    /// axum
    Axum,
    /// actix-web
    #[serde(alias = "actix-web")]
    Actix,
    /// Custom annotation `#[smart_doc(...)]`
    Custom,
}

impl FromStr for FrameworkKind {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "auto" => Ok(Self::Auto),
            "axum" => Ok(Self::Axum),
            "actix" | "actix-web" => Ok(Self::Actix),
            "custom" => Ok(Self::Custom),
            other => Err(format!(
                "unsupported framework: {other} (expected one of: axum, actix, custom, auto)"
            )),
        }
    }
}

impl fmt::Display for FrameworkKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Auto => "auto",
            Self::Axum => "axum",
            Self::Actix => "actix",
            Self::Custom => "custom",
        })
    }
}

/// Output formats
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum OutputFormat {
    /// Markdown
    Markdown,
    /// Single-file HTML
    Html,
    /// OpenAPI 3.0 JSON
    #[serde(alias = "openApi", alias = "open-api")]
    OpenApi,
    /// Postman Collection v2.1 JSON
    Postman,
}

impl FromStr for OutputFormat {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "markdown" | "md" => Ok(Self::Markdown),
            "html" => Ok(Self::Html),
            "openapi" | "open-api" | "open_api" => Ok(Self::OpenApi),
            "postman" => Ok(Self::Postman),
            other => Err(format!(
                "unsupported output format: {other} (expected one of: markdown, html, openapi, postman)"
            )),
        }
    }
}

impl fmt::Display for OutputFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Markdown => "markdown",
            Self::Html => "html",
            Self::OpenApi => "openapi",
            Self::Postman => "postman",
        })
    }
}

/// Mock / example data settings
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct MockConfig {
    /// Whether to prefer `@example` values from doc comments when generating sample JSON
    pub use_example_tag: bool,
    /// Maximum recursion depth when expanding nested structs
    pub max_depth: usize,
}

impl Default for MockConfig {
    fn default() -> Self {
        Self {
            use_example_tag: true,
            max_depth: 5,
        }
    }
}

/// A global request header applied to every endpoint
/// (same keys as smart-doc's `requestHeaders` config items)
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct HeaderConfig {
    /// Header name, e.g. `token`
    pub name: String,
    /// Header type, e.g. `string`
    #[serde(rename = "type")]
    pub ty: String,
    /// Header description
    pub desc: String,
    /// Example value
    pub value: Option<String>,
    /// Whether the header is required
    pub required: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_minimal_config() {
        let config = Config::from_toml(
            r#"
            projectName = "demo"
            sourceRoots = ["src", "common/src"]
            framework = "axum"
            formats = ["markdown", "html", "openapi", "postman"]
            "#,
        )
        .unwrap();
        assert_eq!(config.project_name, "demo");
        assert_eq!(config.framework, FrameworkKind::Axum);
        assert_eq!(config.formats.len(), 4);
        assert_eq!(config.server_url, "http://localhost:8080");
    }

    #[test]
    fn format_roundtrip() {
        for fmt in ["markdown", "html", "openapi", "postman"] {
            let parsed: OutputFormat = fmt.parse().unwrap();
            assert_eq!(parsed.to_string(), fmt);
        }
    }

    #[test]
    fn parse_request_headers() {
        let config = Config::from_toml(
            r#"
            projectName = "demo"

            [[requestHeaders]]
            name = "token"
            type = "string"
            desc = "Authentication token"
            value = "kk"
            required = false
            "#,
        )
        .unwrap();
        assert_eq!(config.request_headers.len(), 1);
        let header = &config.request_headers[0];
        assert_eq!(header.name, "token");
        assert_eq!(header.ty, "string");
        assert_eq!(header.value.as_deref(), Some("kk"));
        assert!(!header.required);
    }
}
