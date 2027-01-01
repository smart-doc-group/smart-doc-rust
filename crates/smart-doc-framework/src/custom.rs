//! Custom adapter: framework-agnostic, reads `#[smart_doc(...)]` annotations on functions
//!
//! Usage:
//! ```ignore
//! /// Get user detail
//! #[smart_doc(method = "GET", path = "/users/{id}", tag = "User Management")]
//! pub async fn get_user() {}
//! ```

use smart_doc_core::Result;
use smart_doc_core::model::{Api, HttpMethod};
use smart_doc_parser::ScannedFile;
use smart_doc_parser::ast::extract_fns;
use smart_doc_parser::attribute::{AttrArgs, attr_name};
use smart_doc_resolver::SymbolTable;

use crate::adapter::{
    FrameworkAdapter, fill_doc_meta, group_of, parse_path_variables, query_params_from_fn,
    request_body_from_fn, responses_from_fn,
};

/// Custom annotation adapter
pub struct CustomAdapter;

impl FrameworkAdapter for CustomAdapter {
    fn name(&self) -> &'static str {
        "custom"
    }

    fn matches(&self, file: &ScannedFile) -> bool {
        file.content.contains("smart_doc")
    }

    fn extract(&self, file: &ScannedFile, symbols: &SymbolTable) -> Result<Vec<Api>> {
        let default_group = group_of(file);
        let mut apis = Vec::new();
        for func in extract_fns(&file.ast, &file.path) {
            for attr in &func.attrs {
                if attr_name(attr) != "smart_doc" {
                    continue;
                }
                let args = AttrArgs::parse(attr);
                let Some(path) = args.get("path") else {
                    continue;
                };
                let method = args
                    .get("method")
                    .and_then(HttpMethod::parse)
                    .unwrap_or(HttpMethod::Get);
                let group = args
                    .get("tag")
                    .or_else(|| args.get("group"))
                    .map(str::to_string)
                    .unwrap_or_else(|| default_group.clone());
                let description = args
                    .get("description")
                    .map(str::to_string)
                    .unwrap_or_else(|| func.doc.clone());
                let mut api = Api {
                    name: func.name.clone(),
                    group,
                    method,
                    path: path.to_string(),
                    path_variables: parse_path_variables(path),
                    description,
                    deprecated: args.get("deprecated").is_some(),
                    since: args.get("since").map(str::to_string),
                    ..Default::default()
                };
                fill_doc_meta(&mut api, &func.attrs);
                // Handler signature: `Json<T>` / `Query<T>` parameters and `Json<T>` return types
                api.request_body = request_body_from_fn(&func, symbols);
                api.query_params = query_params_from_fn(&func, symbols);
                api.responses = responses_from_fn(&func, symbols);
                apis.push(api);
            }
        }
        Ok(apis)
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    #[test]
    fn extracts_smart_doc_annotations() {
        let src = r#"
            /// Get user detail
            #[smart_doc(method = "GET", path = "/users/{id}", tag = "User Management", since = "1.2.0")]
            pub async fn get_user() {}

            pub async fn not_annotated() {}
        "#;
        let file = ScannedFile {
            path: PathBuf::from("src/user.rs"),
            content: src.to_string(),
            ast: syn::parse_str(src).unwrap(),
        };
        assert!(CustomAdapter.matches(&file));
        let apis = CustomAdapter.extract(&file, &SymbolTable::new()).unwrap();
        assert_eq!(apis.len(), 1);
        let api = &apis[0];
        assert_eq!(api.method, HttpMethod::Get);
        assert_eq!(api.path, "/users/{id}");
        assert_eq!(api.group, "User Management");
        assert_eq!(api.description, "Get user detail");
        assert_eq!(api.since.as_deref(), Some("1.2.0"));
        assert_eq!(api.path_variables[0].name, "id");
    }
}
