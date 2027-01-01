//! actix-web adapter: recognizes `#[get("/path")]`, `#[route("/path", method = "POST")]` attribute macros

use smart_doc_core::Result;
use smart_doc_core::model::{Api, HttpMethod};
use smart_doc_parser::ScannedFile;
use smart_doc_parser::ast::{FnDef, extract_fns};
use smart_doc_parser::attribute::{AttrArgs, attr_name};
use smart_doc_resolver::SymbolTable;

use crate::adapter::{FrameworkAdapter, fill_doc_meta, group_of, parse_path_variables};

/// actix-web framework adapter
pub struct ActixAdapter;

impl FrameworkAdapter for ActixAdapter {
    fn name(&self) -> &'static str {
        "actix"
    }

    fn matches(&self, file: &ScannedFile) -> bool {
        [
            "actix_web",
            "#[get(",
            "#[post(",
            "#[put(",
            "#[delete(",
            "#[patch(",
            "#[head(",
            "#[route(",
        ]
        .iter()
        .any(|kw| file.content.contains(kw))
    }

    fn extract(&self, file: &ScannedFile, _symbols: &SymbolTable) -> Result<Vec<Api>> {
        let group = group_of(file);
        let mut apis = Vec::new();
        for func in extract_fns(&file.ast, &file.path) {
            apis.extend(apis_from_fn(&func, &group));
        }
        // TODO: support App::new().service(web::resource("/x").route(web::get().to(handler)))
        Ok(apis)
    }
}

fn apis_from_fn(func: &FnDef, group: &str) -> Vec<Api> {
    let mut apis = Vec::new();
    for attr in &func.attrs {
        let name = attr_name(attr);
        match name.as_str() {
            // #[get("/path")] / #[post("/path")] ...
            "get" | "post" | "put" | "delete" | "patch" | "head" => {
                let Some(method) = HttpMethod::parse(&name) else {
                    continue;
                };
                let args = AttrArgs::parse(attr);
                let Some(path) = args.first_positional() else {
                    continue;
                };
                apis.push(build_api(func, group, method, path));
            }
            // #[route("/path", method = "GET", method = "POST")]
            "route" => {
                let args = AttrArgs::parse(attr);
                let Some(path) = args.first_positional() else {
                    continue;
                };
                let mut methods: Vec<HttpMethod> = args
                    .get_all("method")
                    .into_iter()
                    .filter_map(HttpMethod::parse)
                    .collect();
                if methods.is_empty() {
                    methods.push(HttpMethod::Get);
                }
                for method in methods {
                    apis.push(build_api(func, group, method, path));
                }
            }
            _ => {}
        }
    }
    apis
}

fn build_api(func: &FnDef, group: &str, method: HttpMethod, path: &str) -> Api {
    let mut api = Api {
        name: func.name.clone(),
        group: group.to_string(),
        method,
        path: path.to_string(),
        path_variables: parse_path_variables(path),
        description: func.doc.clone(),
        ..Default::default()
    };
    fill_doc_meta(&mut api, &func.attrs);
    api
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    #[test]
    fn extracts_actix_routes() {
        let src = r#"
            /// Get user
            #[get("/users/{id}")]
            pub async fn get_user() {}

            /// Create or update user
            #[route("/users", method = "POST", method = "PUT")]
            pub async fn save_user() {}

            /// Not a route handler
            pub async fn helper() {}
        "#;
        let file = ScannedFile {
            path: PathBuf::from("src/handlers.rs"),
            content: src.to_string(),
            ast: syn::parse_str(src).unwrap(),
        };
        assert!(ActixAdapter.matches(&file));
        let apis = ActixAdapter.extract(&file, &SymbolTable::new()).unwrap();
        assert_eq!(apis.len(), 3);

        assert_eq!(apis[0].method, HttpMethod::Get);
        assert_eq!(apis[0].path, "/users/{id}");
        assert_eq!(apis[0].path_variables[0].name, "id");

        let save: Vec<HttpMethod> = apis
            .iter()
            .filter(|a| a.name == "save_user")
            .map(|a| a.method)
            .collect();
        assert_eq!(save, vec![HttpMethod::Post, HttpMethod::Put]);
    }
}
