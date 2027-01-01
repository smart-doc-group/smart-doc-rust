//! Custom framework adapter driven by the `[framework]` config section.
//!
//! - `[framework.routes]`: route macro name -> HTTP method (`get = "GET"`)
//! - `[framework.controller].macros`: macros marking a controller (inline module or
//!   impl block); the first string argument is a path prefix for the routes inside
//! - `[framework.extractors]`: extractor type name -> data location
//!   (`body` / `query` / `path` / `form` / `header`)
//! - `[framework.response]`: `transparent_wrappers` (e.g. `Json`) and `result_types`
//!   (e.g. `Result`) unwrapped to find the response body
//! - `[framework.ignore].types`: handler parameter types that are ignored
//!
//! The `#[smart_doc(method = "GET", path = "/users/{id}")]` annotation is still supported.

use smart_doc_core::Result;
use smart_doc_core::config::{ExtractorKind, FrameworkConfig};
use smart_doc_core::model::{Api, ApiResponse, HttpMethod, TypeRef};
use smart_doc_parser::ScannedFile;
use smart_doc_parser::ast::{FnDef, line_of};
use smart_doc_parser::attribute::{AttrArgs, attr_name};
use smart_doc_parser::comment::parse_tags;
use smart_doc_resolver::{SymbolTable, to_type_ref};
use syn::spanned::Spanned;

use crate::adapter::{
    FORM_CONTENT_TYPE, FrameworkAdapter, fill_doc_meta, group_of, parse_path_variables,
};

/// Custom framework adapter (configuration-driven)
pub struct CustomAdapter {
    config: FrameworkConfig,
}

impl Default for CustomAdapter {
    fn default() -> Self {
        Self::new(FrameworkConfig::default())
    }
}

impl CustomAdapter {
    pub fn new(config: FrameworkConfig) -> Self {
        Self { config }
    }
}

impl FrameworkAdapter for CustomAdapter {
    fn name(&self) -> &'static str {
        "custom"
    }

    fn matches(&self, file: &ScannedFile) -> bool {
        if file.content.contains("smart_doc") {
            return true;
        }
        let route_hit = self
            .config
            .routes
            .keys()
            .any(|mac| file.content.contains(&format!("#[{mac}(")));
        let controller_hit = self
            .config
            .controller
            .macros
            .iter()
            .any(|mac| file.content.contains(&format!("#[{mac}(")));
        route_hit || controller_hit
    }

    fn extract(&self, file: &ScannedFile, symbols: &SymbolTable) -> Result<Vec<Api>> {
        let group = group_of(file);
        let mut apis = Vec::new();
        self.walk(&file.ast.items, "", &group, file, symbols, &mut apis);
        Ok(apis)
    }
}

impl CustomAdapter {
    /// Walk items, tracking the path prefix contributed by controller macros
    fn walk(
        &self,
        items: &[syn::Item],
        prefix: &str,
        group: &str,
        file: &ScannedFile,
        symbols: &SymbolTable,
        out: &mut Vec<Api>,
    ) {
        for item in items {
            match item {
                syn::Item::Fn(item_fn) => {
                    if has_cfg_test(&item_fn.attrs) {
                        continue;
                    }
                    let func = fn_def_from(
                        item_fn.sig.clone(),
                        &item_fn.attrs,
                        file,
                        line_of(item_fn.span()),
                    );
                    self.apis_from_fn(&func, prefix, group, symbols, out);
                }
                syn::Item::Mod(item_mod) => {
                    if has_cfg_test(&item_mod.attrs) {
                        continue;
                    }
                    let mod_prefix = match self.controller_prefix(&item_mod.attrs) {
                        Some(path) => join_paths(prefix, &path),
                        None => prefix.to_string(),
                    };
                    if let Some((_, inner)) = &item_mod.content {
                        self.walk(inner, &mod_prefix, group, file, symbols, out);
                    }
                }
                syn::Item::Impl(item_impl) => {
                    let impl_prefix = match self.controller_prefix(&item_impl.attrs) {
                        Some(path) => join_paths(prefix, &path),
                        None => prefix.to_string(),
                    };
                    for impl_item in &item_impl.items {
                        let syn::ImplItem::Fn(method) = impl_item else {
                            continue;
                        };
                        if has_cfg_test(&method.attrs) {
                            continue;
                        }
                        let func = fn_def_from(
                            method.sig.clone(),
                            &method.attrs,
                            file,
                            line_of(method.span()),
                        );
                        self.apis_from_fn(&func, &impl_prefix, group, symbols, out);
                    }
                }
                _ => {}
            }
        }
    }

    /// Path prefix from a controller macro (its first string argument)
    fn controller_prefix(&self, attrs: &[syn::Attribute]) -> Option<String> {
        attrs.iter().find_map(|attr| {
            if !self
                .config
                .controller
                .macros
                .iter()
                .any(|mac| mac == &attr_name(attr))
            {
                return None;
            }
            AttrArgs::parse(attr).first_positional().map(str::to_string)
        })
    }

    fn apis_from_fn(
        &self,
        func: &FnDef,
        prefix: &str,
        group: &str,
        symbols: &SymbolTable,
        out: &mut Vec<Api>,
    ) {
        for attr in &func.attrs {
            let name = attr_name(attr);
            if let Some(method) = self.config.routes.get(&name) {
                // Route macro from `[framework.routes]`, e.g. `#[get("/users")]`
                let Some(method) = HttpMethod::parse(method) else {
                    continue;
                };
                let args = AttrArgs::parse(attr);
                let Some(path) = args.first_positional() else {
                    continue;
                };
                let path = join_paths(prefix, path);
                out.push(self.build_api(func, group, method, &path, symbols));
            } else if name == "smart_doc" {
                // Legacy annotation `#[smart_doc(method = "GET", path = "/users")]`
                let args = AttrArgs::parse(attr);
                let Some(path) = args.get("path") else {
                    continue;
                };
                let method = args
                    .get("method")
                    .and_then(HttpMethod::parse)
                    .unwrap_or(HttpMethod::Get);
                let mut api = self.build_api(func, group, method, &join_paths(prefix, path), symbols);
                if let Some(tag) = args.get("tag").or_else(|| args.get("group")) {
                    api.group = tag.to_string();
                }
                if let Some(description) = args.get("description") {
                    api.description = description.to_string();
                }
                if args.get("deprecated").is_some() {
                    api.deprecated = true;
                }
                if let Some(since) = args.get("since") {
                    api.since = Some(since.to_string());
                }
                out.push(api);
            }
        }
    }

    fn build_api(
        &self,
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
        self.apply_params(&mut api, func, symbols);
        self.apply_response(&mut api, func, symbols);
        api
    }

    /// Apply handler parameters according to `[framework.extractors]`
    fn apply_params(&self, api: &mut Api, func: &FnDef, symbols: &SymbolTable) {
        for arg in &func.sig.inputs {
            let syn::FnArg::Typed(pat_type) = arg else {
                continue;
            };
            let Some((wrapper, inner)) = wrapper_of(&pat_type.ty) else {
                continue;
            };
            if self.config.ignore.types.iter().any(|t| t == &wrapper) {
                continue;
            }
            let Some(kind) = self.config.extractors.get(&wrapper) else {
                continue;
            };
            match kind {
                ExtractorKind::Body => {
                    if let Some(schema) = symbols.schema_of(&inner) {
                        api.request_body = Some(schema);
                    }
                }
                ExtractorKind::Form => {
                    if let Some(schema) = symbols.schema_of(&inner) {
                        api.request_body = Some(schema);
                        api.content_type = FORM_CONTENT_TYPE.to_string();
                    }
                }
                ExtractorKind::Query => {
                    if let Some(schema) = symbols.schema_of(&inner) {
                        api.query_params = schema.fields;
                    }
                }
                ExtractorKind::Header => {
                    if let Some(schema) = symbols.schema_of(&inner) {
                        for field in schema.fields {
                            if !api.headers.iter().any(|h| h.name == field.name) {
                                api.headers.push(field);
                            }
                        }
                    }
                }
                ExtractorKind::Path => {
                    if let Some(schema) = symbols.schema_of(&inner) {
                        for var in &mut api.path_variables {
                            if let Some(field) = schema.fields.iter().find(|f| f.name == var.name) {
                                var.ty = field.ty.clone();
                                if var.description.is_empty() {
                                    var.description = field.description.clone();
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    /// Apply the response body according to `[framework.response]`
    fn apply_response(&self, api: &mut Api, func: &FnDef, symbols: &SymbolTable) {
        let syn::ReturnType::Type(_, ty) = &func.sig.output else {
            return;
        };
        let Some(body_ty) = self.response_body_type(ty) else {
            return;
        };
        if let Some(schema) = symbols.schema_of(&body_ty) {
            api.responses = vec![ApiResponse {
                status: 200,
                description: "OK".to_string(),
                body: Some(schema),
            }];
        }
    }

    /// Find the response body type by unwrapping `result_types` and `transparent_wrappers`
    fn response_body_type(&self, ty: &syn::Type) -> Option<TypeRef> {
        match ty {
            syn::Type::Path(type_path) => {
                let segment = type_path.path.segments.last()?;
                let syn::PathArguments::AngleBracketed(args) = &segment.arguments else {
                    return None;
                };
                let name = segment.ident.to_string();
                let inner = args.args.iter().find_map(|arg| match arg {
                    syn::GenericArgument::Type(inner) => Some(inner),
                    _ => None,
                })?;
                if self
                    .config
                    .response
                    .transparent_wrappers
                    .iter()
                    .any(|wrapper| wrapper == &name)
                {
                    // Unwrap result types nested inside a transparent wrapper
                    if let Some(inner_name) = last_segment_ident(inner) {
                        if self
                            .config
                            .response
                            .result_types
                            .iter()
                            .any(|result| result == &inner_name)
                        {
                            return self.response_body_type(inner);
                        }
                    }
                    return Some(to_type_ref(inner));
                }
                if self
                    .config
                    .response
                    .result_types
                    .iter()
                    .any(|result| result == &name)
                {
                    return self.response_body_type(inner);
                }
                None
            }
            syn::Type::Reference(reference) => self.response_body_type(&reference.elem),
            syn::Type::Paren(paren) => self.response_body_type(&paren.elem),
            syn::Type::Group(group) => self.response_body_type(&group.elem),
            _ => None,
        }
    }
}

/// Return `(wrapper_name, inner_type)` for a path type like `Json<T>` / `web::Json<T>`
fn wrapper_of(ty: &syn::Type) -> Option<(String, TypeRef)> {
    match ty {
        syn::Type::Path(type_path) => {
            let segment = type_path.path.segments.last()?;
            let syn::PathArguments::AngleBracketed(args) = &segment.arguments else {
                return None;
            };
            let inner = args.args.iter().find_map(|arg| match arg {
                syn::GenericArgument::Type(inner) => Some(to_type_ref(inner)),
                _ => None,
            })?;
            Some((segment.ident.to_string(), inner))
        }
        syn::Type::Reference(reference) => wrapper_of(&reference.elem),
        syn::Type::Paren(paren) => wrapper_of(&paren.elem),
        syn::Type::Group(group) => wrapper_of(&group.elem),
        _ => None,
    }
}

fn last_segment_ident(ty: &syn::Type) -> Option<String> {
    let syn::Type::Path(type_path) = ty else {
        return None;
    };
    type_path
        .path
        .segments
        .last()
        .map(|segment| segment.ident.to_string())
}

fn fn_def_from(
    sig: syn::Signature,
    attrs: &[syn::Attribute],
    file: &ScannedFile,
    line: usize,
) -> FnDef {
    FnDef {
        name: sig.ident.to_string(),
        doc: parse_tags(attrs).description,
        attrs: attrs.to_vec(),
        sig,
        file: file.path.clone(),
        line,
    }
}

/// Join a controller prefix and a route path: `join_paths("/users", "/{id}")` -> `/users/{id}`
fn join_paths(prefix: &str, path: &str) -> String {
    let prefix = prefix.trim_end_matches('/');
    let path = path.trim_end_matches('/');
    if path.is_empty() {
        if prefix.is_empty() {
            "/".to_string()
        } else {
            prefix.to_string()
        }
    } else if path.starts_with('/') {
        format!("{prefix}{path}")
    } else {
        format!("{prefix}/{path}")
    }
}

fn has_cfg_test(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(|attr| {
        attr.path().is_ident("cfg")
            && matches!(&attr.meta, syn::Meta::List(list) if list.tokens.to_string().contains("test"))
    })
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use smart_doc_core::config::{
        ControllerConfig, ExtractorKind, FrameworkKind, IgnoreConfig, ResponseConfig,
    };

    use super::*;

    fn custom_framework() -> FrameworkConfig {
        FrameworkConfig {
            name: FrameworkKind::Custom,
            routes: [
                ("get".to_string(), "GET".to_string()),
                ("post".to_string(), "POST".to_string()),
                ("put".to_string(), "PUT".to_string()),
                ("delete".to_string(), "DELETE".to_string()),
                ("patch".to_string(), "PATCH".to_string()),
            ]
            .into_iter()
            .collect(),
            controller: ControllerConfig {
                macros: vec!["controller".to_string(), "rest_controller".to_string()],
            },
            extractors: [
                ("Json".to_string(), ExtractorKind::Body),
                ("Query".to_string(), ExtractorKind::Query),
                ("Path".to_string(), ExtractorKind::Path),
                ("Form".to_string(), ExtractorKind::Form),
                ("Header".to_string(), ExtractorKind::Header),
            ]
            .into_iter()
            .collect(),
            response: ResponseConfig {
                transparent_wrappers: vec!["Json".to_string()],
                result_types: vec!["Result".to_string(), "AppResult".to_string()],
            },
            ignore: IgnoreConfig {
                types: vec![
                    "State".to_string(),
                    "Extension".to_string(),
                    "HttpRequest".to_string(),
                    "DatabaseConnection".to_string(),
                ],
            },
        }
    }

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
        let adapter = CustomAdapter::default();
        assert!(adapter.matches(&file));
        let apis = adapter.extract(&file, &SymbolTable::new()).unwrap();
        assert_eq!(apis.len(), 1);
        let api = &apis[0];
        assert_eq!(api.method, HttpMethod::Get);
        assert_eq!(api.path, "/users/{id}");
        assert_eq!(api.group, "User Management");
        assert_eq!(api.description, "Get user detail");
        assert_eq!(api.since.as_deref(), Some("1.2.0"));
        assert_eq!(api.path_variables[0].name, "id");
    }

    #[test]
    fn extracts_routes_controllers_and_extractors_from_config() {
        let src = r#"
            #[derive(Deserialize)]
            pub struct CreateUserReq {
                /// Username
                pub user_name: String,
            }

            #[derive(Serialize)]
            pub struct User {
                /// User ID
                pub id: i64,
            }

            #[derive(Deserialize)]
            pub struct UserQuery {
                /// Keyword
                pub keyword: Option<String>,
            }

            #[rest_controller("/users")]
            mod users {
                /// Get user detail
                #[get("/{id}")]
                pub async fn get_user(
                    _state: State<AppState>,
                    _path: Path<UserId>,
                ) -> Result<Json<User>, AppError> {}

                /// Create user
                #[post("/")]
                pub async fn create_user(
                    _body: Json<CreateUserReq>,
                ) -> AppResult<Json<User>> {}

                /// Search users
                #[get("/search")]
                pub async fn search_users(_query: Query<UserQuery>) -> Json<Vec<User>> {}
            }

            #[rest_controller("/orders")]
            impl OrderController {
                /// List orders
                #[get("")]
                pub async fn list_orders(&self) -> Json<User> {}
            }
        "#;
        let file = ScannedFile {
            path: PathBuf::from("src/users.rs"),
            content: src.to_string(),
            ast: syn::parse_str(src).unwrap(),
        };
        let mut symbols = SymbolTable::new();
        for def in smart_doc_parser::ast::extract_structs(&file.ast, &file.path) {
            symbols.insert_struct(def);
        }
        let adapter = CustomAdapter::new(custom_framework());
        assert!(adapter.matches(&file));
        let apis = adapter.extract(&file, &symbols).unwrap();
        assert_eq!(apis.len(), 4);

        // Controller prefix + route path; `State` is ignored; `Result<Json<T>, E>` unwrapped
        let get_user = apis.iter().find(|a| a.name == "get_user").unwrap();
        assert_eq!(get_user.method, HttpMethod::Get);
        assert_eq!(get_user.path, "/users/{id}");
        assert_eq!(get_user.path_variables[0].name, "id");
        assert_eq!(get_user.responses[0].body.as_ref().unwrap().name, "User");

        // `Json<T>` extractor becomes the request body; `AppResult` is a result type
        let create = apis.iter().find(|a| a.name == "create_user").unwrap();
        assert_eq!(create.method, HttpMethod::Post);
        assert_eq!(create.path, "/users");
        assert_eq!(create.request_body.as_ref().unwrap().name, "CreateUserReq");
        assert_eq!(create.responses[0].body.as_ref().unwrap().name, "User");

        // `Query<T>` extractor becomes the query parameters
        let search = apis.iter().find(|a| a.name == "search_users").unwrap();
        assert_eq!(search.path, "/users/search");
        assert_eq!(search.query_params.len(), 1);
        assert_eq!(search.query_params[0].name, "keyword");

        // Impl-block controller: method handlers with the impl prefix
        let list = apis.iter().find(|a| a.name == "list_orders").unwrap();
        assert_eq!(list.path, "/orders");
        assert_eq!(list.responses[0].body.as_ref().unwrap().name, "User");
    }
}
