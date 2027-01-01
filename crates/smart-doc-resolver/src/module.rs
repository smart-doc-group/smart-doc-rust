//! Module path derivation: file path -> module path (e.g. `src/api/user.rs` -> `api::user`)

use std::path::Path;

/// Derive module path segments from the scan root and a file path
///
/// Strips the `src` prefix and the `mod.rs` / `lib.rs` / `main.rs` placeholder segments.
pub fn module_path(root: &Path, file: &Path) -> Vec<String> {
    let rel = file.strip_prefix(root).unwrap_or(file);
    let mut segments: Vec<String> = rel
        .components()
        .map(|c| c.as_os_str().to_string_lossy().to_string())
        .collect();

    if let Some(last) = segments.last_mut() {
        if let Some(stem) = last.strip_suffix(".rs") {
            *last = stem.to_string();
        }
    }
    if matches!(
        segments.last().map(String::as_str),
        Some("mod" | "lib" | "main")
    ) {
        segments.pop();
    }
    if segments.first().map(String::as_str) == Some("src") {
        segments.remove(0);
    }
    segments
}

/// Render module path segments as `crate::api::user`
pub fn qualified_path(segments: &[String]) -> String {
    if segments.is_empty() {
        "crate".to_string()
    } else {
        format!("crate::{}", segments.join("::"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn derives_module_path() {
        let root = Path::new("src");
        assert_eq!(module_path(root, Path::new("src/api/user.rs")), vec!["api", "user"]);
        assert_eq!(module_path(root, Path::new("src/api/mod.rs")), vec!["api"]);
        assert_eq!(module_path(root, Path::new("src/main.rs")), Vec::<String>::new());
        assert_eq!(qualified_path(&["api".into(), "user".into()]), "crate::api::user");
    }
}
