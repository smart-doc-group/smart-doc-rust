//! smart-doc-generator: render the documentation model as Markdown / HTML / OpenAPI / Postman

pub mod html;
pub mod markdown;
pub mod openapi;
pub mod postman;

use std::path::PathBuf;

use smart_doc_core::Result;
use smart_doc_core::config::{Config, OutputFormat};
use smart_doc_core::model::ApiDoc;

/// Information about a generated file
#[derive(Debug, Clone)]
pub struct GeneratedFile {
    pub format: OutputFormat,
    pub path: PathBuf,
}

/// Render the `ApiDoc` into all configured formats and return the generated files
pub fn generate_all(doc: &ApiDoc, config: &Config) -> Result<Vec<GeneratedFile>> {
    std::fs::create_dir_all(&config.output_dir)?;
    let stem = if doc.project_name.is_empty() {
        "api"
    } else {
        doc.project_name.as_str()
    };

    let mut files = Vec::new();
    for format in &config.formats {
        let (file_name, content) = match format {
            OutputFormat::Markdown => (format!("{stem}.md"), markdown::generate(doc, config)),
            OutputFormat::Html => (format!("{stem}.html"), html::generate(doc, config)),
            OutputFormat::OpenApi => (format!("{stem}-openapi.json"), openapi::generate(doc, config)?),
            OutputFormat::Postman => (format!("{stem}-postman.json"), postman::generate(doc, config)?),
        };
        let path = config.output_dir.join(file_name);
        std::fs::write(&path, content)?;
        files.push(GeneratedFile {
            format: *format,
            path,
        });
    }
    Ok(files)
}
