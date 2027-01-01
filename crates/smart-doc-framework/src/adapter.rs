//! Framework adapter abstraction: recognize route declarations and extract endpoints

use smart_doc_core::config::FrameworkKind;
use smart_doc_core::model::{Api, ApiResponse, Field, Schema, TypeRef};
use smart_doc_core::Result;
use smart_doc_parser::ScannedFile;
use smart_doc_parser::ast::FnDef;
use smart_doc_parser::comment::parse_tags;
use smart_doc_resolver::{SymbolTable, to_type_ref};

use crate::actix::ActixAdapter;
use crate::axum::AxumAdapter;
use crate::custom::CustomAdapter;

/// Framework adapter
pub trait FrameworkAdapter {
    fn name(&self) -> &'static str;

    /// Quick check whether the file may contain this framework's route declarations
    /// (text-based, avoids misparsing)
    fn matches(&self, file: &ScannedFile) -> bool;

    /// Extract endpoints from a single file
    fn extract(&self, file: &ScannedFile, symbols: &SymbolTable) -> Result<Vec<Api>>;
}

/// Return the adapter for the configured kind; `Auto` tries all built-in adapters in turn
pub fn adapter_for(kind: FrameworkKind) -> Box<dyn FrameworkAdapter> {
    match kind {
        FrameworkKind::Axum => Box::new(AxumAdapter),
        FrameworkKind::Actix => Box::new(ActixAdapter),
        FrameworkKind::Custom => Box::new(CustomAdapter),
        FrameworkKind::Auto => Box::new(AutoAdapter::new(vec![
            Box::new(AxumAdapter),
            Box::new(ActixAdapter),
            Box::new(CustomAdapter),
        ])),
    }
}

/// Auto-detect adapter: merges extraction results from all matching adapters
struct AutoAdapter {
    adapters: Vec<Box<dyn FrameworkAdapter>>,
}

impl AutoAdapter {
    fn new(adapters: Vec<Box<dyn FrameworkAdapter>>) -> Self {
        Self { adapters }
    }
}

impl FrameworkAdapter for AutoAdapter {
    fn name(&self) -> &'static str {
        "auto"
    }

    fn matches(&self, file: &ScannedFile) -> bool {
        self.adapters.iter().any(|a| a.matches(file))
    }

    fn extract(&self, file: &ScannedFile, symbols: &SymbolTable) -> Result<Vec<Api>> {
        let mut apis = Vec::new();
        for adapter in &self.adapters {
            if adapter.matches(file) {
                apis.extend(adapter.extract(file, symbols)?);
            }
        }
        Ok(apis)
    }
}

/// Extract path variables from a path template; supports `/users/{id}` (axum/actix)
/// and `/users/:id` (legacy/custom) syntax
pub fn parse_path_variables(path: &str) -> Vec<Field> {
    let mut out = Vec::new();
    for segment in path.split('/') {
        let name = if let Some(rest) = segment
            .strip_prefix('{')
            .and_then(|s| s.strip_suffix('}'))
        {
            rest
        } else if let Some(rest) = segment.strip_prefix(':') {
            rest
        } else {
            continue;
        };
        // Strip path constraints, e.g. `{id:path}` -> `id`
        let name = name.split(':').next().unwrap_or(name);
        if name.is_empty() {
            continue;
        }
        out.push(Field {
            name: name.to_string(),
            ty: TypeRef::new("String"),
            required: true,
            description: String::new(),
            example: None,
            default_value: None,
        });
    }
    out
}

/// Endpoint group: file name without extension
pub(crate) fn group_of(file: &ScannedFile) -> String {
    file.path
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default()
}

/// Supplement endpoint metadata from `@param` / `@since` / `@deprecated` doc tags,
/// and recognize Rust's built-in `#[deprecated]` attribute
pub(crate) fn fill_doc_meta(api: &mut Api, attrs: &[syn::Attribute]) {
    let tags = parse_tags(attrs);
    for var in &mut api.path_variables {
        if let Some((_, desc)) = tags.params.iter().find(|(name, _)| *name == var.name) {
            var.description = desc.clone();
        }
    }
    if api.since.is_none() {
        api.since = tags.since;
    }
    if tags.deprecated.is_some() || attrs.iter().any(|a| a.path().is_ident("deprecated")) {
        api.deprecated = true;
    }
}

/// Extract the request body schema from handler parameters: `Json<T>` (axum)
/// or `web::Json<T>` (actix-web) resolves to the schema of `T`
pub(crate) fn request_body_from_fn(func: &FnDef, symbols: &SymbolTable) -> Option<Schema> {
    let body_ty = func.sig.inputs.iter().find_map(|arg| match arg {
        syn::FnArg::Typed(pat_type) => wrapper_type_arg(&pat_type.ty, "Json"),
        syn::FnArg::Receiver(_) => None,
    })?;
    symbols.schema_of(&body_ty)
}

/// Extract query parameters from `Query<T>` / `web::Query<T>` handler parameters
pub(crate) fn query_params_from_fn(func: &FnDef, symbols: &SymbolTable) -> Vec<Field> {
    func.sig
        .inputs
        .iter()
        .find_map(|arg| match arg {
            syn::FnArg::Typed(pat_type) => wrapper_type_arg(&pat_type.ty, "Query"),
            syn::FnArg::Receiver(_) => None,
        })
        .and_then(|ty| symbols.schema_of(&ty))
        .map(|schema| schema.fields)
        .unwrap_or_default()
}

/// Extract JSON response bodies from the handler return type:
/// `Json<T>`, `Result<Json<T>, E>`, `HttpResponse<Json<T>>` resolve to the schema of `T`
pub(crate) fn responses_from_fn(func: &FnDef, symbols: &SymbolTable) -> Vec<ApiResponse> {
    let syn::ReturnType::Type(_, ty) = &func.sig.output else {
        return Vec::new();
    };
    let Some(response_ty) = wrapper_type_arg(ty, "Json") else {
        return Vec::new();
    };
    match symbols.schema_of(&response_ty) {
        Some(schema) => vec![ApiResponse {
            status: 200,
            description: "OK".to_string(),
            body: Some(schema),
        }],
        None => Vec::new(),
    }
}

/// Find the `T` in `Wrapper<T>` (e.g. `Json<T>` / `Query<T>` / `web::Json<T>`),
/// looking through wrapper types such as `Result<T, E>` and `HttpResponse<T>`
fn wrapper_type_arg(ty: &syn::Type, wrapper: &str) -> Option<TypeRef> {
    match ty {
        syn::Type::Path(type_path) => {
            let segment = type_path.path.segments.last()?;
            let args = match &segment.arguments {
                syn::PathArguments::AngleBracketed(args) => args,
                _ => return None,
            };
            if segment.ident == wrapper {
                return args.args.iter().find_map(|arg| match arg {
                    syn::GenericArgument::Type(inner) => Some(to_type_ref(inner)),
                    _ => None,
                });
            }
            // Wrapper types: Result<Json<T>, E>, HttpResponse<Json<T>>, ...
            args.args.iter().find_map(|arg| match arg {
                syn::GenericArgument::Type(inner) => wrapper_type_arg(inner, wrapper),
                _ => None,
            })
        }
        syn::Type::Reference(reference) => wrapper_type_arg(&reference.elem, wrapper),
        syn::Type::Paren(paren) => wrapper_type_arg(&paren.elem, wrapper),
        syn::Type::Group(group) => wrapper_type_arg(&group.elem, wrapper),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_path_variables() {
        let vars = parse_path_variables("/api/users/{id}/orders/{order_id}");
        let names: Vec<&str> = vars.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(names, vec!["id", "order_id"]);

        let vars = parse_path_variables("/users/:id");
        assert_eq!(vars.len(), 1);
        assert_eq!(vars[0].name, "id");

        let vars = parse_path_variables("/users/{id:path}");
        assert_eq!(vars[0].name, "id");
    }
}
