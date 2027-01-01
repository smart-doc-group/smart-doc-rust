//! Shared pipeline: source -> documentation model, and baseline snapshot I/O

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use smart_doc_core::config::Config;
use smart_doc_core::model::{Api, ApiDoc, Field, Schema, TypeRef};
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
    let files = Scanner::new(config.scan.include.clone())
        .exclude(config.scan.exclude.clone())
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

    let mut apis = collect_apis(&files, &symbols, &config.framework)?;
    apply_base_path(&mut apis, &config.server.base_path);
    apply_global_headers(&mut apis, config);
    let mut schemas = symbols.all_schemas();
    instantiate_generic_schemas(&apis, &symbols, &mut schemas);
    let doc = ApiDoc {
        project_name: config.project.name.clone(),
        apis,
        schemas,
    };
    Ok(BuildOutput {
        doc,
        scanned_files: files.len(),
    })
}

/// Prepend `[server].base_path` to every endpoint path
/// (paths that already start with it are left unchanged)
fn apply_base_path(apis: &mut [Api], base_path: &str) {
    let base = base_path.trim_end_matches('/');
    if base.is_empty() {
        return;
    }
    let base = if base.starts_with('/') {
        base.to_string()
    } else {
        format!("/{base}")
    };
    for api in apis {
        if api.path == base || api.path.starts_with(&format!("{base}/")) {
            continue;
        }
        let path = if api.path.is_empty() || api.path == "/" {
            base.clone()
        } else if api.path.starts_with('/') {
            format!("{base}{}", api.path)
        } else {
            format!("{base}/{}", api.path)
        };
        api.path = path;
    }
}

/// Instantiate schemas for generic types used inside endpoint bodies/responses
/// (e.g. `Page<Order>` under the key `Page<Order>`) so nested generic types can be
/// expanded in generated documentation and mock examples
fn instantiate_generic_schemas(
    apis: &[Api],
    symbols: &SymbolTable,
    schemas: &mut BTreeMap<String, Schema>,
) {
    let mut queue: Vec<TypeRef> = Vec::new();
    for api in apis {
        if let Some(body) = &api.request_body {
            queue.extend(body.fields.iter().map(|f| f.ty.clone()));
        }
        for response in &api.responses {
            if let Some(body) = &response.body {
                queue.extend(body.fields.iter().map(|f| f.ty.clone()));
            }
        }
    }

    let mut seen: BTreeSet<String> = BTreeSet::new();
    while let Some(ty) = queue.pop() {
        let ty = ty.strip_option().clone();
        if ty.is_vec() {
            if let Some(inner) = ty.inner() {
                queue.push(inner.clone());
            }
            continue;
        }
        if ty.is_map() {
            if let Some(value) = ty.map_value() {
                queue.push(value.clone());
            }
            continue;
        }
        if ty.generics.is_empty() {
            continue;
        }
        let key = ty.type_key();
        if !seen.insert(key.clone()) {
            continue;
        }
        if let Some(mut schema) = symbols.schema_of(&ty) {
            // Store under the canonical type key
            schema.name = key.clone();
            queue.extend(schema.fields.iter().map(|f| f.ty.clone()));
            schemas.insert(key, schema);
        }
    }
}

/// Convert the config's global `requestHeaders` into model fields
fn global_header_fields(config: &Config) -> Vec<Field> {
    config
        .request_headers
        .iter()
        .filter(|header| !header.name.is_empty())
        .map(|header| Field {
            name: header.name.clone(),
            ty: TypeRef::new(if header.ty.is_empty() {
                "string".to_string()
            } else {
                header.ty.clone()
            }),
            required: header.required,
            description: header.desc.clone(),
            example: header.value.clone(),
            default_value: None,
        })
        .collect()
}

/// Add the global request headers to every endpoint (handler-specific headers win)
fn apply_global_headers(apis: &mut [Api], config: &Config) {
    let global = global_header_fields(config);
    if global.is_empty() {
        return;
    }
    for api in apis {
        let mut headers = global.clone();
        headers.extend(
            api.headers
                .drain(..)
                .filter(|header| !global.iter().any(|g| g.name == header.name)),
        );
        api.headers = headers;
    }
}

/// Default path of the baseline snapshot
pub fn snapshot_path(config: &Config) -> PathBuf {
    config.output.directory.join(SNAPSHOT_FILE)
}

/// Save the baseline snapshot (JSON serialization of `ApiDoc`) for the `diff` command
pub fn save_snapshot(doc: &ApiDoc, config: &Config) -> Result<PathBuf> {
    std::fs::create_dir_all(&config.output.directory)?;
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

#[cfg(test)]
mod tests {
    use smart_doc_core::config::HeaderConfig;

    use super::*;

    #[test]
    fn applies_base_path_prefix() {
        let mut apis = vec![
            Api {
                path: "/users".to_string(),
                ..Default::default()
            },
            Api {
                path: "/api/orders".to_string(),
                ..Default::default()
            },
            Api {
                path: "/".to_string(),
                ..Default::default()
            },
        ];
        apply_base_path(&mut apis, "/api");
        assert_eq!(apis[0].path, "/api/users");
        // Already prefixed paths are left unchanged
        assert_eq!(apis[1].path, "/api/orders");
        assert_eq!(apis[2].path, "/api");
    }

    #[test]
    fn instantiates_nested_generic_schemas() {
        use smart_doc_core::model::ApiResponse;

        let file: syn::File = syn::parse_str(
            r#"
            pub struct Page<T> {
                /// Records
                pub list: Vec<T>,
            }

            pub struct Order {
                /// Order ID
                pub id: i64,
            }

            pub struct ApiResult<T> {
                /// Payload
                pub data: T,
            }
            "#,
        )
        .unwrap();
        let mut symbols = SymbolTable::new();
        for def in smart_doc_parser::ast::extract_structs(&file, Path::new("src/lib.rs")) {
            symbols.insert_struct(def);
        }
        let mut schemas = symbols.all_schemas();
        // Response body `ApiResult<Page<Order>>`
        let body = symbols
            .schema_of(&TypeRef::generic(
                "ApiResult",
                vec![TypeRef::generic("Page", vec![TypeRef::new("Order")])],
            ))
            .unwrap();
        let apis = vec![Api {
            name: "list_orders".to_string(),
            path: "/orders".to_string(),
            responses: vec![ApiResponse {
                status: 200,
                description: "OK".to_string(),
                body: Some(body),
            }],
            ..Default::default()
        }];

        instantiate_generic_schemas(&apis, &symbols, &mut schemas);
        let page = schemas
            .get("Page<Order>")
            .expect("instantiated Page<Order> schema");
        let list = page.fields.iter().find(|f| f.name == "list").unwrap();
        assert!(list.ty.is_vec());
        assert_eq!(list.ty.inner().unwrap().name, "Order");
    }

    #[test]
    fn converts_and_applies_global_headers() {
        let mut config = Config::default();
        config.request_headers = vec![HeaderConfig {
            name: "token".to_string(),
            ty: "string".to_string(),
            desc: "Authentication token".to_string(),
            value: Some("kk".to_string()),
            required: false,
        }];
        let mut apis = vec![
            Api::default(),
            Api {
                headers: vec![Field {
                    name: "X-Request-Id".to_string(),
                    ..Default::default()
                }],
                ..Default::default()
            },
        ];
        apply_global_headers(&mut apis, &config);
        assert_eq!(apis[0].headers.len(), 1);
        let token = &apis[0].headers[0];
        assert_eq!(token.name, "token");
        assert_eq!(token.ty.name, "string");
        assert_eq!(token.description, "Authentication token");
        assert_eq!(token.example.as_deref(), Some("kk"));
        // Handler-specific headers are kept after the global ones
        let names: Vec<&str> = apis[1].headers.iter().map(|h| h.name.as_str()).collect();
        assert_eq!(names, vec!["token", "X-Request-Id"]);
    }
}
