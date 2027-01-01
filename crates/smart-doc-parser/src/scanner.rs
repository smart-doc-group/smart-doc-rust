use std::path::{Path, PathBuf};

use smart_doc_core::{Error, Result};
use walkdir::WalkDir;

/// A single scanned Rust source file
#[derive(Debug, Clone)]
pub struct ScannedFile {
    pub path: PathBuf,
    /// Raw source text (needed for comment parsing / framework detection)
    pub content: String,
    /// Syntax tree parsed by syn
    pub ast: syn::File,
}

/// Source scanner: walks all `.rs` files under `source_roots`
#[derive(Debug, Clone)]
pub struct Scanner {
    roots: Vec<PathBuf>,
    exclude: Vec<String>,
}

impl Scanner {
    pub fn new(roots: impl IntoIterator<Item = PathBuf>) -> Self {
        Self {
            roots: roots.into_iter().collect(),
            exclude: Vec::new(),
        }
    }

    /// Exclude path fragments (substring match), e.g. `"tests"`, `"generated"`
    pub fn exclude(mut self, patterns: impl IntoIterator<Item = String>) -> Self {
        self.exclude.extend(patterns);
        self
    }

    /// Scan all source files; results are sorted by path for stable output
    pub fn scan(&self) -> Result<Vec<ScannedFile>> {
        let mut files = Vec::new();
        for root in &self.roots {
            if !root.exists() {
                return Err(Error::Config(format!(
                    "source root does not exist: {}",
                    root.display()
                )));
            }
            let walker = WalkDir::new(root)
                .into_iter()
                .filter_entry(|e| !self.is_excluded(e.path()));
            for entry in walker.filter_map(|e| e.ok()) {
                let path = entry.path();
                if !entry.file_type().is_file() || path.extension().is_none_or(|e| e != "rs") {
                    continue;
                }
                let content = std::fs::read_to_string(path).map_err(|e| Error::Parse {
                    file: path.display().to_string(),
                    message: format!("failed to read file: {e}"),
                })?;
                let ast = syn::parse_file(&content).map_err(|e| Error::Parse {
                    file: path.display().to_string(),
                    message: format!("{e} (line {})", e.span().start().line),
                })?;
                files.push(ScannedFile {
                    path: path.to_path_buf(),
                    content,
                    ast,
                });
            }
        }
        files.sort_by(|a, b| a.path.cmp(&b.path));
        files.dedup_by(|a, b| a.path == b.path);
        Ok(files)
    }

    fn is_excluded(&self, path: &Path) -> bool {
        if path
            .components()
            .any(|c| c.as_os_str() == "target" || c.as_os_str() == ".git")
        {
            return true;
        }
        let s = path.to_string_lossy();
        self.exclude.iter().any(|p| !p.is_empty() && s.contains(p.as_str()))
    }
}
