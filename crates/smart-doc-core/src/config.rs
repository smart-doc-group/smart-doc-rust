use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::{Error, Result};

/// Project metadata
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default, rename_all = "snake_case")]
pub struct ProjectConfig {
    /// Project name, used in document titles and output file names
    pub name: String,
    /// Project version, used in OpenAPI `info.version`
    pub version: String,
    /// Project description, used in OpenAPI `info.description`
    pub description: String,
}

impl Default for ProjectConfig {
    fn default() -> Self {
        Self {
            name: "smart-doc".to_string(),
            version: "1.0.0".to_string(),
            description: String::new(),
        }
    }
}

/// Server settings
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default, rename_all = "snake_case")]
pub struct ServerConfig {
    /// Server address used in OpenAPI servers and request examples
    pub url: String,
    /// Base path prepended to every endpoint path, e.g. `/api`
    pub base_path: String,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            url: "http://localhost:8080".to_string(),
            base_path: String::new(),
        }
    }
}

/// Source scanning settings
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default, rename_all = "snake_case")]
pub struct ScanConfig {
    /// Source roots to scan; relative paths resolve against the config file's directory
    pub include: Vec<PathBuf>,
    /// Path fragments to exclude (e.g. `"src/tests"`)
    pub exclude: Vec<String>,
}

impl Default for ScanConfig {
    fn default() -> Self {
        Self {
            include: vec![PathBuf::from("src")],
            exclude: Vec::new(),
        }
    }
}

/// Where an extractor wrapper sends its data
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ExtractorKind {
    /// JSON / plain request body
    #[default]
    Body,
    /// Query parameters
    Query,
    /// Path parameters
    Path,
    /// Url-encoded form body
    Form,
    /// Request headers
    Header,
}

/// Controller macro settings
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(default, rename_all = "snake_case")]
pub struct ControllerConfig {
    /// Macros marking a controller (module or impl block); the first string
    /// argument is a path prefix for every route inside
    pub macros: Vec<String>,
}

/// Response wrapper settings
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(default, rename_all = "snake_case")]
pub struct ResponseConfig {
    /// Wrapper types unwrapped to find the response body, e.g. `Json`
    pub transparent_wrappers: Vec<String>,
    /// Result-like types unwrapped to their first type argument, e.g. `Result`
    pub result_types: Vec<String>,
}

/// Handler parameter types to ignore
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(default, rename_all = "snake_case")]
pub struct IgnoreConfig {
    /// Parameter type names that are ignored (e.g. `State`, `HttpRequest`)
    pub types: Vec<String>,
}

/// Framework settings; `name = "custom"` drives the configuration-driven adapter
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default, rename_all = "snake_case")]
pub struct FrameworkConfig {
    /// Framework kind: `auto` / `axum` / `actix` / `custom`
    pub name: FrameworkKind,
    /// Route macro name -> HTTP method, e.g. `get = "GET"`
    pub routes: BTreeMap<String, String>,
    /// Controller macro settings
    pub controller: ControllerConfig,
    /// Extractor type name -> data location, e.g. `Json = "body"`
    pub extractors: BTreeMap<String, ExtractorKind>,
    /// Response wrapper settings
    pub response: ResponseConfig,
    /// Handler parameter types to ignore
    pub ignore: IgnoreConfig,
}

impl Default for FrameworkConfig {
    fn default() -> Self {
        Self {
            name: FrameworkKind::Auto,
            routes: BTreeMap::new(),
            controller: ControllerConfig::default(),
            extractors: BTreeMap::new(),
            response: ResponseConfig::default(),
            ignore: IgnoreConfig::default(),
        }
    }
}

/// Output settings
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default, rename_all = "snake_case")]
pub struct OutputConfig {
    /// Output directory
    pub directory: PathBuf,
    /// Output formats to generate
    pub formats: Vec<OutputFormat>,
    /// `true`: a single Markdown file for all endpoints (AllInOne);
    /// `false`: one `<group>Api.md` file per handler group, like smart-doc's non-allInOne mode
    #[serde(alias = "allInOne")]
    pub all_in_one: bool,
}

impl Default for OutputConfig {
    fn default() -> Self {
        Self {
            directory: PathBuf::from("target/smart-doc"),
            formats: vec![OutputFormat::Markdown, OutputFormat::OpenApi],
            all_in_one: true,
        }
    }
}

/// Mock / example data settings
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default, rename_all = "snake_case")]
pub struct MockConfig {
    /// Whether mock-based request / response examples are rendered
    pub enabled: bool,
    /// Mock locale (reserved for localized mock values)
    pub locale: String,
    /// Whether to prefer `@example` values from doc comments when generating sample JSON
    #[serde(alias = "useExampleTag")]
    pub use_example_tag: bool,
    /// Maximum recursion depth when expanding nested structs
    #[serde(alias = "maxDepth")]
    pub max_depth: usize,
}

impl Default for MockConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            locale: "en".to_string(),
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

/// Project configuration, loaded from `smart-doc.toml`
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(default, rename_all = "snake_case")]
pub struct Config {
    /// Project metadata
    pub project: ProjectConfig,
    /// Server settings
    pub server: ServerConfig,
    /// Source scanning settings
    pub scan: ScanConfig,
    /// Framework settings (route macros, extractors, response wrappers, ...)
    pub framework: FrameworkConfig,
    /// Doc type mapping: Rust type name -> `"base:format"`, e.g. `Uuid = "string:uuid"`
    pub types: BTreeMap<String, String>,
    /// Output settings
    pub output: OutputConfig,
    /// Mock / example data settings
    pub mock: MockConfig,
    /// Global request headers applied to every endpoint
    #[serde(alias = "requestHeaders")]
    pub request_headers: Vec<HeaderConfig>,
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
                for root in &mut config.scan.include {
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

    /// Split a configured type mapping like `"string:uuid"` into `(type, format)`
    pub fn type_spec(&self, rust_type: &str) -> Option<(&str, Option<&str>)> {
        let spec = self.types.get(rust_type)?;
        let mut parts = spec.splitn(2, ':');
        let base = parts.next().unwrap_or("string");
        Some((base, parts.next()))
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
    /// Configuration-driven custom framework (`[framework]` section)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_full_config() {
        let config = Config::from_toml(
            r#"
[project]
name = "user-management"
version = "1.0.0"
description = "User management API documentation"

[server]
url = "http://localhost:8080"
base_path = "/api"

[scan]
include = ["src"]
exclude = ["src/tests", "src/mock"]

[framework]
name = "custom"

[framework.routes]
get = "GET"
post = "POST"
put = "PUT"
delete = "DELETE"
patch = "PATCH"

[framework.controller]
macros = ["controller", "rest_controller"]

[framework.extractors]
Json = "body"
Query = "query"
Path = "path"
Form = "form"
Header = "header"

[framework.response]
transparent_wrappers = ["Json"]
result_types = ["Result", "AppResult"]

[framework.ignore]
types = ["State", "Extension", "HttpRequest", "DatabaseConnection"]

[types]
Uuid = "string:uuid"
DateTime = "string:date-time"
Decimal = "string:decimal"

[output]
directory = "target/smart-doc"
formats = ["html", "markdown", "openapi"]

[mock]
enabled = true
locale = "zh_CN"
"#,
        )
        .unwrap();
        assert_eq!(config.project.name, "user-management");
        assert_eq!(config.project.version, "1.0.0");
        assert_eq!(config.project.description, "User management API documentation");
        assert_eq!(config.server.url, "http://localhost:8080");
        assert_eq!(config.server.base_path, "/api");
        assert_eq!(config.scan.include, vec![PathBuf::from("src")]);
        assert_eq!(config.scan.exclude, vec!["src/tests", "src/mock"]);
        assert_eq!(config.framework.name, FrameworkKind::Custom);
        assert_eq!(config.framework.routes.get("post").map(String::as_str), Some("POST"));
        assert_eq!(config.framework.controller.macros, vec!["controller", "rest_controller"]);
        assert_eq!(config.framework.extractors.get("Json"), Some(&ExtractorKind::Body));
        assert_eq!(config.framework.extractors.get("Header"), Some(&ExtractorKind::Header));
        assert_eq!(config.framework.response.transparent_wrappers, vec!["Json"]);
        assert_eq!(config.framework.response.result_types, vec!["Result", "AppResult"]);
        assert_eq!(config.framework.ignore.types.len(), 4);
        assert_eq!(config.type_spec("Uuid"), Some(("string", Some("uuid"))));
        assert_eq!(config.type_spec("DateTime"), Some(("string", Some("date-time"))));
        assert_eq!(config.output.directory, PathBuf::from("target/smart-doc"));
        assert_eq!(
            config.output.formats,
            vec![OutputFormat::Html, OutputFormat::Markdown, OutputFormat::OpenApi]
        );
        assert!(config.output.all_in_one);
        assert!(config.mock.enabled);
        assert_eq!(config.mock.locale, "zh_CN");
    }

    #[test]
    fn parse_minimal_config_uses_defaults() {
        let config = Config::from_toml("").unwrap();
        assert_eq!(config.project.name, "smart-doc");
        assert_eq!(config.project.version, "1.0.0");
        assert_eq!(config.server.url, "http://localhost:8080");
        assert_eq!(config.scan.include, vec![PathBuf::from("src")]);
        assert_eq!(config.framework.name, FrameworkKind::Auto);
        assert_eq!(
            config.output.formats,
            vec![OutputFormat::Markdown, OutputFormat::OpenApi]
        );
        assert!(config.output.all_in_one);
        assert!(config.mock.enabled);
    }

    #[test]
    fn parse_request_headers() {
        let config = Config::from_toml(
            r#"
[project]
name = "demo"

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

    #[test]
    fn parse_output_and_mock_flags() {
        let config = Config::from_toml(
            r#"
[output]
all_in_one = false
formats = ["markdown"]

[mock]
enabled = false
use_example_tag = false
max_depth = 3
"#,
        )
        .unwrap();
        assert!(!config.output.all_in_one);
        assert_eq!(config.output.formats, vec![OutputFormat::Markdown]);
        assert!(!config.mock.enabled);
        assert!(!config.mock.use_example_tag);
        assert_eq!(config.mock.max_depth, 3);
    }

    #[test]
    fn format_roundtrip() {
        for fmt in ["markdown", "html", "openapi", "postman"] {
            let parsed: OutputFormat = fmt.parse().unwrap();
            assert_eq!(parsed.to_string(), fmt);
        }
    }
}
