//! axum adapter: recognizes `Router::new().route("/path", get(handler))` routes

use std::collections::HashMap;

use smart_doc_core::Result;
use smart_doc_core::model::{Api, HttpMethod};
use smart_doc_parser::ScannedFile;
use smart_doc_parser::ast::{FnDef, extract_fns};
use smart_doc_resolver::SymbolTable;
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{Expr, Token};

use crate::adapter::{
    FrameworkAdapter, fill_doc_meta, group_of, parse_path_variables, query_params_from_fn,
    request_body_from_fn, responses_from_fn,
};

/// axum framework adapter
pub struct AxumAdapter;

impl FrameworkAdapter for AxumAdapter {
    fn name(&self) -> &'static str {
        "axum"
    }

    fn matches(&self, file: &ScannedFile) -> bool {
        file.content.contains("Router") && file.content.contains(".route(")
    }

    fn extract(&self, file: &ScannedFile, symbols: &SymbolTable) -> Result<Vec<Api>> {
        let mut collector = RouteCollector::default();
        collector.visit_file(&file.ast);
        // Chained calls are visited in reverse source order; sort by path literal position
        collector.routes.sort_by_key(|route| route.position);

        let local_fns: HashMap<String, FnDef> = extract_fns(&file.ast, &file.path)
            .into_iter()
            .map(|f| (f.name.clone(), f))
            .collect();
        let group = group_of(file);

        let mut apis = Vec::new();
        for route in collector.routes {
            for (method, handler) in route.methods {
                let func = local_fns.get(&handler).or_else(|| symbols.get_fn(&handler));
                let description = func.map(|f| f.doc.clone()).unwrap_or_default();
                let mut api = Api {
                    name: handler,
                    group: group.clone(),
                    method,
                    path: route.path.clone(),
                    path_variables: parse_path_variables(&route.path),
                    description,
                    ..Default::default()
                };
                if let Some(func) = func {
                    fill_doc_meta(&mut api, &func.attrs);
                    // Handler signature: `Json<T>` / `Query<T>` parameters and `Json<T>` return types
                    api.request_body = request_body_from_fn(func, symbols);
                    api.query_params = query_params_from_fn(func, symbols);
                    api.responses = responses_from_fn(func, symbols);
                }
                apis.push(api);
            }
        }
        // TODO: support `Router::nest("/prefix", ...)` path prefixes
        // TODO: extract `Path<T>` / header extractor parameters from handler signatures
        Ok(apis)
    }
}

#[derive(Debug, Default)]
struct RouteCollector {
    routes: Vec<RouteDecl>,
}

#[derive(Debug)]
struct RouteDecl {
    path: String,
    methods: Vec<(HttpMethod, String)>,
    /// Source position (line, column) of the path literal, used to restore source order
    position: (usize, usize),
}

impl<'ast> Visit<'ast> for RouteCollector {
    fn visit_expr_method_call(&mut self, node: &'ast syn::ExprMethodCall) {
        if node.method == "route" {
            if let Some(route) = parse_route_call(&node.args) {
                self.routes.push(route);
            }
        }
        visit::visit_expr_method_call(self, node);
    }
}

/// Parse arguments of `.route("/path", get(handler).post(other))`
fn parse_route_call(args: &Punctuated<Expr, Token![,]>) -> Option<RouteDecl> {
    let mut iter = args.iter();
    let path_expr = iter.next()?;
    let Expr::Lit(lit) = path_expr else {
        return None;
    };
    let syn::Lit::Str(path) = &lit.lit else {
        return None;
    };
    let mut methods = Vec::new();
    for expr in iter {
        methods.extend(extract_methods(expr));
    }
    if methods.is_empty() {
        return None;
    }
    let start = lit.span().start();
    Some(RouteDecl {
        path: path.value(),
        methods,
        position: (start.line, start.column),
    })
}

/// Extract (HTTP method, handler name) from expressions like `get(handler)` / `get(a).post(b)`
fn extract_methods(expr: &Expr) -> Vec<(HttpMethod, String)> {
    match expr {
        Expr::Call(call) => {
            let Expr::Path(func) = &*call.func else {
                return Vec::new();
            };
            let name = func
                .path
                .segments
                .last()
                .map(|s| s.ident.to_string())
                .unwrap_or_default();
            let Some(method) = method_from_name(&name) else {
                return Vec::new();
            };
            let handler = call.args.first().map(handler_name).unwrap_or_default();
            vec![(method, handler)]
        }
        Expr::MethodCall(call) => {
            // Chained form: get(list).post(create) -> recurse into receiver first
            let mut out = extract_methods(&call.receiver);
            if let Some(method) = method_from_name(&call.method.to_string()) {
                let handler = call.args.first().map(handler_name).unwrap_or_default();
                out.push((method, handler));
            }
            out
        }
        Expr::Paren(paren) => extract_methods(&paren.expr),
        _ => Vec::new(),
    }
}

fn method_from_name(name: &str) -> Option<HttpMethod> {
    match name {
        "get" => Some(HttpMethod::Get),
        "post" => Some(HttpMethod::Post),
        "put" => Some(HttpMethod::Put),
        "delete" => Some(HttpMethod::Delete),
        "patch" => Some(HttpMethod::Patch),
        "head" => Some(HttpMethod::Head),
        "options" => Some(HttpMethod::Options),
        _ => None,
    }
}

fn handler_name(expr: &Expr) -> String {
    match expr {
        Expr::Path(path) => path
            .path
            .segments
            .last()
            .map(|s| s.ident.to_string())
            .unwrap_or_else(|| "<handler>".to_string()),
        Expr::Closure(_) => "<closure>".to_string(),
        Expr::Reference(reference) => handler_name(&reference.expr),
        _ => "<handler>".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    fn scanned(src: &str) -> ScannedFile {
        ScannedFile {
            path: PathBuf::from("src/routes.rs"),
            content: src.to_string(),
            ast: syn::parse_str(src).unwrap(),
        }
    }

    #[test]
    fn extracts_axum_routes() {
        let file = scanned(
            r#"
            use axum::{routing::{get, post}, Json, Router};

            /// User information
            #[derive(Serialize)]
            #[serde(rename_all = "camelCase")]
            pub struct User {
                /// User ID
                pub id: i64,
            }

            /// Create user request
            #[derive(Deserialize)]
            pub struct CreateUserRequest {
                /// Username
                pub user_name: String,
            }

            /// List users
            pub async fn list_users() -> Json<Vec<User>> {}

            /// Create user
            pub async fn create_user(_body: Json<CreateUserRequest>) -> Json<User> {}

            /// Get user detail
            ///
            /// @param id User ID
            /// @since 1.1.0
            pub async fn get_user() {}

            pub fn app() -> Router {
                Router::new()
                    .route("/users", get(list_users).post(create_user))
                    .route("/users/{id}", get(get_user))
            }
            "#,
        );
        let mut symbols = SymbolTable::new();
        for def in smart_doc_parser::ast::extract_structs(&file.ast, &file.path) {
            symbols.insert_struct(def);
        }
        assert!(AxumAdapter.matches(&file));
        let apis = AxumAdapter.extract(&file, &symbols).unwrap();
        assert_eq!(apis.len(), 3);

        let list = &apis[0];
        assert_eq!(list.path, "/users");
        assert_eq!(list.method, HttpMethod::Get);
        assert_eq!(list.name, "list_users");
        assert_eq!(list.description, "List users");
        // Response type from the `Json<Vec<User>>` return type (item schema of the Vec)
        assert_eq!(list.responses.len(), 1);
        let list_body = list.responses[0].body.as_ref().unwrap();
        assert_eq!(list_body.name, "User");
        assert_eq!(list_body.fields[0].name, "id");

        // Request body from `Json<CreateUserRequest>` and response from `Json<User>`
        let create = apis.iter().find(|a| a.name == "create_user").unwrap();
        let body = create.request_body.as_ref().unwrap();
        assert_eq!(body.name, "CreateUserRequest");
        assert_eq!(body.fields[0].name, "user_name");
        assert_eq!(create.responses[0].body.as_ref().unwrap().name, "User");

        let get_user = apis.iter().find(|a| a.path == "/users/{id}").unwrap();
        assert_eq!(get_user.path_variables.len(), 1);
        assert_eq!(get_user.path_variables[0].name, "id");
        // @param / @since tags are propagated into endpoint metadata
        assert_eq!(get_user.path_variables[0].description, "User ID");
        assert_eq!(get_user.since.as_deref(), Some("1.1.0"));
    }
}
