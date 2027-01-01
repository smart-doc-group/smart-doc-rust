//! actix-web adapter: recognizes `#[get("/path")]`, `#[route("/path", method = "POST")]` attribute macros

use smart_doc_core::Result;
use smart_doc_core::model::{Api, HttpMethod};
use smart_doc_parser::ScannedFile;
use smart_doc_parser::ast::{FnDef, extract_fns};
use smart_doc_parser::attribute::{AttrArgs, attr_name};
use smart_doc_resolver::SymbolTable;

use crate::adapter::{
    FrameworkAdapter, fill_doc_meta, group_of, parse_path_variables, request_body_from_fn,
    responses_from_fn,
};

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

    fn extract(&self, file: &ScannedFile, symbols: &SymbolTable) -> Result<Vec<Api>> {
        let group = group_of(file);
        let mut apis = Vec::new();
        for func in extract_fns(&file.ast, &file.path) {
            apis.extend(apis_from_fn(&func, &group, symbols));
        }
        // TODO: support App::new().service(web::resource("/x").route(web::get().to(handler)))
        Ok(apis)
    }
}

fn apis_from_fn(func: &FnDef, group: &str, symbols: &SymbolTable) -> Vec<Api> {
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
                apis.push(build_api(func, group, method, path, symbols));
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
                    apis.push(build_api(func, group, method, path, symbols));
                }
            }
            _ => {}
        }
    }
    apis
}

fn build_api(
    func: &FnDef,
    group: &str,
    method: HttpMethod,
    path: &str,
    symbols: &SymbolTable,
) -> Api {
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
    // Handler signature: `web::Json<T>` parameters and return types
    api.request_body = request_body_from_fn(func, symbols);
    api.responses = responses_from_fn(func, symbols);
    api
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    #[test]
    fn extracts_actix_routes() {
        let src = r#"
            #[derive(Deserialize)]
            pub struct SaveProductRequest {
                /// Product name
                pub product_name: String,
                /// Price (in cents)
                pub price_cents: i64,
                /// Tag list
                pub tags: Vec<String>,
            }

            #[derive(Serialize)]
            #[serde(rename_all = "camelCase")]
            pub struct Product {
                /// Product ID
                pub id: i64,
            }

            /// Get user
            #[get("/users/{id}")]
            pub async fn get_user() {}

            /// Create or update user
            #[route("/users", method = "POST", method = "PUT")]
            pub async fn save_user() {}

            /// Save product
            ///
            /// @param id Product ID
            #[route("/products/{id}", method = "PUT", method = "PATCH")]
            pub async fn save_product(
                _path: web::Path<i64>,
                _body: web::Json<SaveProductRequest>,
            ) -> web::Json<Product> {}

            /// Not a route handler
            pub async fn helper() {}
        "#;
        let file = ScannedFile {
            path: PathBuf::from("src/handlers.rs"),
            content: src.to_string(),
            ast: syn::parse_str(src).unwrap(),
        };
        let mut symbols = SymbolTable::new();
        for def in smart_doc_parser::ast::extract_structs(&file.ast, &file.path) {
            symbols.insert_struct(def);
        }
        assert!(ActixAdapter.matches(&file));
        let apis = ActixAdapter.extract(&file, &symbols).unwrap();
        assert_eq!(apis.len(), 5);

        assert_eq!(apis[0].method, HttpMethod::Get);
        assert_eq!(apis[0].path, "/users/{id}");
        assert_eq!(apis[0].path_variables[0].name, "id");
        assert!(apis[0].request_body.is_none());

        let save: Vec<HttpMethod> = apis
            .iter()
            .filter(|a| a.name == "save_user")
            .map(|a| a.method)
            .collect();
        assert_eq!(save, vec![HttpMethod::Post, HttpMethod::Put]);

        // Handler signature: `web::Json<T>` parameter and return type are extracted
        let products: Vec<&Api> = apis.iter().filter(|a| a.name == "save_product").collect();
        assert_eq!(products.len(), 2);
        let api = products[0];
        let body = api.request_body.as_ref().unwrap();
        assert_eq!(body.name, "SaveProductRequest");
        let field_names: Vec<&str> = body.fields.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(field_names, vec!["product_name", "price_cents", "tags"]);
        assert_eq!(api.responses.len(), 1);
        assert_eq!(api.responses[0].body.as_ref().unwrap().name, "Product");
        assert_eq!(api.path_variables[0].description, "Product ID");
    }
}
