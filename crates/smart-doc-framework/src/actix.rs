//! actix-web adapter: recognizes `#[get("/path")]`, `#[route("/path", method = "POST")]` attribute macros
//! and resolves `web::scope("/prefix")` prefixes from route registration files

use std::collections::HashMap;

use smart_doc_core::Result;
use smart_doc_core::model::{Api, HttpMethod};
use smart_doc_parser::ScannedFile;
use smart_doc_parser::ast::{FnDef, extract_fns};
use smart_doc_parser::attribute::{AttrArgs, attr_name};
use smart_doc_resolver::SymbolTable;
use syn::visit::{self, Visit};

use crate::adapter::{
    FrameworkAdapter, apply_path_param_meta, apply_signature, fill_doc_meta, group_of,
    parse_path_variables,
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
    // Handler signature: `web::Path<T>` struct types, `web::Json<T>` / `web::Form<T>`
    // bodies, `web::Query<T>` parameters and `web::Json<T>` return types
    apply_path_param_meta(&mut api, func, symbols);
    fill_doc_meta(&mut api, &func.attrs);
    apply_signature(&mut api, func, symbols);
    api
}

/// Prepend `web::scope("/prefix")` prefixes to endpoint paths.
///
/// Route registration files (e.g. `routes/mod.rs`) mount handlers like
/// `web::scope("/api").service(handlers::products::list_products)`, while the handler
/// itself only declares the relative path in `#[get("/products")]`.
pub(crate) fn apply_scope_prefixes(apis: &mut [Api], files: &[ScannedFile]) {
    let prefixes = scope_prefixes(files);
    if prefixes.is_empty() {
        return;
    }
    for api in apis {
        if let Some(prefix) = prefixes.get(&api.name) {
            api.path = join_scope(prefix, &api.path);
        }
    }
}

/// Collect `web::scope` handler registrations from all files:
/// maps handler function name -> scope prefix
fn scope_prefixes(files: &[ScannedFile]) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for file in files {
        if !file.content.contains("scope") {
            continue;
        }
        let mut collector = ScopeCollector::default();
        collector.visit_file(&file.ast);
        for (prefix, names) in collector.scopes {
            for name in names {
                map.entry(name).or_insert_with(|| prefix.clone());
            }
        }
    }
    map
}

fn join_scope(prefix: &str, path: &str) -> String {
    let prefix = prefix.trim_end_matches('/');
    if prefix.is_empty() {
        return path.to_string();
    }
    match path {
        "" | "/" => prefix.to_string(),
        _ if path.starts_with('/') => format!("{prefix}{path}"),
        _ => format!("{prefix}/{path}"),
    }
}

#[derive(Debug, Default)]
struct ScopeCollector {
    scopes: Vec<(String, Vec<String>)>,
}

impl<'ast> Visit<'ast> for ScopeCollector {
    fn visit_expr_method_call(&mut self, node: &'ast syn::ExprMethodCall) {
        if node.method == "service" {
            let mut names = Vec::new();
            if let Some(prefix) = scope_chain_prefix(node, &mut names) {
                if !names.is_empty() {
                    self.scopes.push((prefix, names));
                }
            }
        }
        visit::visit_expr_method_call(self, node);
    }
}

/// Walk a `.service(...)` chain down to its receiver; if the chain is rooted at
/// `web::scope("/prefix")`, collect handler names and return the prefix
fn scope_chain_prefix(node: &syn::ExprMethodCall, names: &mut Vec<String>) -> Option<String> {
    if let Some(arg) = node.args.first() {
        if let Some(name) = handler_ref_name(arg) {
            names.push(name);
        }
    }
    match &*node.receiver {
        syn::Expr::MethodCall(inner) if inner.method == "service" => {
            scope_chain_prefix(inner, names)
        }
        syn::Expr::Call(call) => scope_call_prefix(call),
        _ => None,
    }
}

/// `web::scope("/prefix")` -> Some("/prefix")
fn scope_call_prefix(call: &syn::ExprCall) -> Option<String> {
    let syn::Expr::Path(func) = &*call.func else {
        return None;
    };
    let last = func.path.segments.last()?;
    if last.ident != "scope" {
        return None;
    }
    match call.args.first()? {
        syn::Expr::Lit(lit) => match &lit.lit {
            syn::Lit::Str(path) => Some(path.value()),
            _ => None,
        },
        _ => None,
    }
}

/// `handlers::products::list_products` -> Some("list_products")
fn handler_ref_name(expr: &syn::Expr) -> Option<String> {
    match expr {
        syn::Expr::Path(path) => path.path.segments.last().map(|s| s.ident.to_string()),
        _ => None,
    }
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

    #[test]
    fn extracts_query_params_and_generic_response() {
        let src = r#"
            #[derive(Deserialize)]
            pub struct ProductQuery {
                /// Keyword matched against product names
                pub keyword: Option<String>,
                /// Page number, starting from 1
                pub page: Option<i32>,
            }

            #[derive(Serialize)]
            pub struct Page<T> {
                /// Total number of records
                pub total: i64,
                /// Records on this page
                pub list: Vec<T>,
            }

            #[derive(Serialize)]
            pub struct Product {
                /// Product ID
                pub id: i64,
            }

            /// Search products
            #[get("/products/search")]
            pub async fn search_products(
                _query: web::Query<ProductQuery>,
            ) -> web::Json<Page<Product>> {}
        "#;
        let file = ScannedFile {
            path: PathBuf::from("src/products.rs"),
            content: src.to_string(),
            ast: syn::parse_str(src).unwrap(),
        };
        let mut symbols = SymbolTable::new();
        for def in smart_doc_parser::ast::extract_structs(&file.ast, &file.path) {
            symbols.insert_struct(def);
        }
        let apis = ActixAdapter.extract(&file, &symbols).unwrap();
        assert_eq!(apis.len(), 1);
        let api = &apis[0];

        // `web::Query<T>` parameters become query params
        assert_eq!(api.query_params.len(), 2);
        assert_eq!(api.query_params[0].name, "keyword");
        assert!(!api.query_params[0].required);
        assert_eq!(api.query_params[0].description, "Keyword matched against product names");
        assert_eq!(api.query_params[1].name, "page");

        // Generic response `Page<Product>`: `T` is substituted with `Product`
        assert_eq!(api.responses.len(), 1);
        let body = api.responses[0].body.as_ref().unwrap();
        assert_eq!(body.name, "Page");
        let list = body.fields.iter().find(|f| f.name == "list").unwrap();
        assert!(list.ty.is_vec());
        assert_eq!(list.ty.inner().unwrap().name, "Product");
    }

    #[test]
    fn applies_web_scope_prefixes() {
        use smart_doc_core::config::{FrameworkConfig, FrameworkKind};

        let handlers_src = r#"
            /// List products
            #[get("/products")]
            pub async fn list_products() {}

            /// Get product detail
            ///
            /// @param id Product ID
            #[get("/products/{id}")]
            pub async fn get_product() {}
        "#;
        let routes_src = r#"
            use actix_web::web;
            use crate::handlers;

            pub fn configure(cfg: &mut web::ServiceConfig) {
                cfg.service(handlers::other::health).service(
                    web::scope("/api")
                        .service(handlers::products::list_products)
                        .service(handlers::products::get_product),
                );
            }
        "#;
        let files = vec![
            ScannedFile {
                path: PathBuf::from("src/handlers/products.rs"),
                content: handlers_src.to_string(),
                ast: syn::parse_str(handlers_src).unwrap(),
            },
            ScannedFile {
                path: PathBuf::from("src/routes/mod.rs"),
                content: routes_src.to_string(),
                ast: syn::parse_str(routes_src).unwrap(),
            },
        ];
        let framework = FrameworkConfig {
            name: FrameworkKind::Actix,
            ..Default::default()
        };
        let apis = crate::collect_apis(&files, &SymbolTable::new(), &framework).unwrap();
        assert_eq!(apis.len(), 2);
        assert_eq!(apis[0].path, "/api/products");
        assert_eq!(apis[1].path, "/api/products/{id}");
        assert_eq!(apis[1].path_variables[0].name, "id");
    }

    #[test]
    fn enriches_path_variables_from_path_struct() {
        let src = r#"
            #[derive(Deserialize)]
            pub struct FileVersionPath {
                /// File ID
                pub file_id: i64,
                /// File version, e.g. `v2`
                pub version: String,
            }

            /// Download a file version
            #[get("/files/{file_id}/versions/{version}")]
            pub async fn download(_path: web::Path<FileVersionPath>) {}
        "#;
        let file = ScannedFile {
            path: PathBuf::from("src/files.rs"),
            content: src.to_string(),
            ast: syn::parse_str(src).unwrap(),
        };
        let mut symbols = SymbolTable::new();
        for def in smart_doc_parser::ast::extract_structs(&file.ast, &file.path) {
            symbols.insert_struct(def);
        }
        let apis = ActixAdapter.extract(&file, &symbols).unwrap();
        assert_eq!(apis.len(), 1);
        let vars = &apis[0].path_variables;
        assert_eq!(vars.len(), 2);
        // Types and descriptions come from the Path struct fields
        assert_eq!(vars[0].name, "file_id");
        assert_eq!(vars[0].ty.name, "i64");
        assert_eq!(vars[0].description, "File ID");
        assert_eq!(vars[1].name, "version");
        assert_eq!(vars[1].ty.name, "String");
        assert_eq!(vars[1].description, "File version, e.g. `v2`");
    }
}
