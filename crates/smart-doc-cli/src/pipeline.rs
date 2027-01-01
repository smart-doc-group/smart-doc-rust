//! Shared pipeline: source -> documentation model, and baseline snapshot I/O

use std::path::{Path, PathBuf};

use smart_doc_core::config::Config;
use smart_doc_core::model::ApiDoc;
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

    let apis = collect_apis(&files, &symbols, config.framework)?;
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
