//! Shared pipeline: source -> documentation model, and baseline snapshot I/O

use std::path::{Path, PathBuf};

use smart_doc_core::config::Config;
use smart_doc_core::model::{Api, ApiDoc, Field, TypeRef};
use smart_doc_core::{Error, Result};
use smart_doc_framework::collect_apis;
use smart_doc_parser::Scanner;
use smart_doc_parser::ast::{extract_enums, extract_fns, extract_structs};
use smart_doc_resolver::SymbolTable;

/// Baseline snapshot file name (inside the output directory)
pub const SNAPSHOT_FILE: &str = "smart-doc-snapshot.json";

/// Result of a full build
pub struct BuildOutput {
    pub doc: ApiDoc,
    /// Number of scanned source files
    pub scanned_files: usize,
}

/// Source -> documentation model: scan, build the symbol table, extract routes, collect schemas
pub fn build_doc(config: &Config) -> Result<BuildOutput> {
    let files = Scanner::new(config.source_roots.clone())
        .exclude(config.exclude.clone())
        .scan()?;

    let mut symbols = SymbolTable::new();
    for file in &files {
        for def in extract_structs(&file.ast, &file.path) {
            symbols.insert_struct(def);
        }
        for def in extract_enums(&file.ast, &file.path) {
            symbols.insert_enum(def);
        }
        for def in extract_fns(&file.ast, &file.path) {
            symbols.insert_fn(def);
        }
    }

    let mut apis = collect_apis(&files, &symbols, config.framework)?;
    apply_global_headers(&mut apis, config);
    let doc = ApiDoc {
        project_name: config.project_name.clone(),
        apis,
        schemas: symbols.all_schemas(),
    };
    Ok(BuildOutput {
        doc,
        scanned_files: files.len(),
    })
}

/// Convert the config's global `requestHeaders` into model fields
fn global_header_fields(config: &Config) -> Vec<Field> {
    config
        .request_headers
        .iter()
        .filter(|header| !header.name.is_empty())
        .map(|header| Field {
            name: header.name.clone(),
            ty: TypeRef::new(if header.ty.is_empty() {
                "string".to_string()
            } else {
                header.ty.clone()
            }),
            required: header.required,
            description: header.desc.clone(),
            example: header.value.clone(),
            default_value: None,
        })
        .collect()
}

/// Add the global request headers to every endpoint (handler-specific headers win)
fn apply_global_headers(apis: &mut [Api], config: &Config) {
    let global = global_header_fields(config);
    if global.is_empty() {
        return;
    }
    for api in apis {
        let mut headers = global.clone();
        headers.extend(
            api.headers
                .drain(..)
                .filter(|header| !global.iter().any(|g| g.name == header.name)),
        );
        api.headers = headers;
    }
}

/// Default path of the baseline snapshot
pub fn snapshot_path(config: &Config) -> PathBuf {
    config.output_dir.join(SNAPSHOT_FILE)
}

/// Save the baseline snapshot (JSON serialization of `ApiDoc`) for the `diff` command
pub fn save_snapshot(doc: &ApiDoc, config: &Config) -> Result<PathBuf> {
    std::fs::create_dir_all(&config.output_dir)?;
    let path = snapshot_path(config);
    let json =
        serde_json::to_string_pretty(doc).map_err(|e| Error::Generate(e.to_string()))?;
    std::fs::write(&path, json)?;
    Ok(path)
}

/// Load a baseline snapshot
pub fn load_snapshot(path: &Path) -> Result<ApiDoc> {
    let text = std::fs::read_to_string(path).map_err(|e| {
        Error::Config(format!(
            "failed to read baseline snapshot {}: {e} (run `cargo smart-doc generate` first to create a baseline)",
            path.display()
        ))
    })?;
    serde_json::from_str(&text)
        .map_err(|e| Error::Config(format!("failed to parse baseline snapshot {}: {e}", path.display())))
}

#[cfg(test)]
mod tests {
    use smart_doc_core::config::HeaderConfig;

    use super::*;

    #[test]
    fn converts_and_applies_global_headers() {
        let mut config = Config::default();
        config.request_headers = vec![HeaderConfig {
            name: "token".to_string(),
            ty: "string".to_string(),
            desc: "Authentication token".to_string(),
            value: Some("kk".to_string()),
            required: false,
        }];
        let mut apis = vec![
            Api::default(),
            Api {
                headers: vec![Field {
                    name: "X-Request-Id".to_string(),
                    ..Default::default()
                }],
                ..Default::default()
            },
        ];
        apply_global_headers(&mut apis, &config);
        assert_eq!(apis[0].headers.len(), 1);
        let token = &apis[0].headers[0];
        assert_eq!(token.name, "token");
        assert_eq!(token.ty.name, "string");
        assert_eq!(token.description, "Authentication token");
        assert_eq!(token.example.as_deref(), Some("kk"));
        // Handler-specific headers are kept after the global ones
        let names: Vec<&str> = apis[1].headers.iter().map(|h| h.name.as_str()).collect();
        assert_eq!(names, vec!["token", "X-Request-Id"]);
    }
}
