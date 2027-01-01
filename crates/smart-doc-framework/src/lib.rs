//! smart-doc-framework: route extraction adapters for web frameworks

pub mod actix;
pub mod adapter;
pub mod axum;
pub mod custom;

pub use adapter::{FrameworkAdapter, adapter_for};

use smart_doc_core::Result;
use smart_doc_core::config::{FrameworkConfig, FrameworkKind};
use smart_doc_core::model::Api;
use smart_doc_parser::ScannedFile;
use smart_doc_resolver::SymbolTable;

/// Run route extraction on all scanned files and collect all endpoints
pub fn collect_apis(
    files: &[ScannedFile],
    symbols: &SymbolTable,
    framework: &FrameworkConfig,
) -> Result<Vec<Api>> {
    let adapter = adapter_for(framework);
    let mut apis = Vec::new();
    for file in files {
        if adapter.matches(file) {
            apis.extend(adapter.extract(file, symbols)?);
        }
    }
    // actix-web: apply `web::scope("/prefix")` prefixes from route registration files
    if matches!(framework.name, FrameworkKind::Actix | FrameworkKind::Auto) {
        actix::apply_scope_prefixes(&mut apis, files);
    }
    Ok(apis)
}
