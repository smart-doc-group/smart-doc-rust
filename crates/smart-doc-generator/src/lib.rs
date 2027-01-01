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
    std::fs::create_dir_all(&config.output.directory)?;
    let stem = if doc.project_name.is_empty() {
        "api"
    } else {
        doc.project_name.as_str()
    };

    let mut files = Vec::new();
    for format in &config.output.formats {
        let outputs: Vec<(String, String)> = match format {
            // Non-allInOne mode: one `<group>Api.md` per handler group
            OutputFormat::Markdown if !config.output.all_in_one => split_markdown(doc, config),
            OutputFormat::Markdown => vec![(format!("{stem}.md"), markdown::generate(doc, config))],
            OutputFormat::Html => vec![(format!("{stem}.html"), html::generate(doc, config))],
            OutputFormat::OpenApi => {
                vec![(format!("{stem}-openapi.json"), openapi::generate(doc, config)?)]
            }
            OutputFormat::Postman => {
                vec![(format!("{stem}-postman.json"), postman::generate(doc, config)?)]
            }
        };
        for (file_name, content) in outputs {
            let path = config.output.directory.join(file_name);
            std::fs::write(&path, content)?;
            files.push(GeneratedFile {
                format: *format,
                path,
            });
        }
    }
    Ok(files)
}

/// One markdown file per group named `<group>Api.md`,
/// like smart-doc's `ApiDoc.md` output when `allInOne` is false
fn split_markdown(doc: &ApiDoc, config: &Config) -> Vec<(String, String)> {
    markdown::groups(doc)
        .into_iter()
        .map(|group| {
            let name = if group.is_empty() {
                "api".to_string()
            } else {
                group.clone()
            };
            let content = markdown::generate_group(doc, config, &group);
            (format!("{name}Api.md"), content)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use smart_doc_core::config::OutputConfig;
    use smart_doc_core::model::{Api, HttpMethod};

    use super::*;

    fn sample_doc() -> ApiDoc {
        ApiDoc {
            project_name: "demo".to_string(),
            apis: vec![
                Api {
                    name: "list_orders".to_string(),
                    group: "orders".to_string(),
                    method: HttpMethod::Get,
                    path: "/orders".to_string(),
                    ..Default::default()
                },
                Api {
                    name: "list_products".to_string(),
                    group: "products".to_string(),
                    method: HttpMethod::Get,
                    path: "/products".to_string(),
                    ..Default::default()
                },
            ],
            ..Default::default()
        }
    }

    fn temp_dir(tag: &str) -> PathBuf {
        std::env::temp_dir().join(format!("smart-doc-{tag}-{}", std::process::id()))
    }

    #[test]
    fn split_markdown_creates_one_file_per_group() {
        let doc = sample_doc();
        let output_dir = temp_dir("split");
        let config = Config {
            output: OutputConfig {
                directory: output_dir.clone(),
                formats: vec![OutputFormat::Markdown],
                all_in_one: false,
            },
            ..Default::default()
        };
        let files = generate_all(&doc, &config).unwrap();
        let names: Vec<String> = files
            .iter()
            .map(|f| f.path.file_name().unwrap().to_string_lossy().to_string())
            .collect();
        assert_eq!(names, vec!["ordersApi.md", "productsApi.md"]);

        let products = std::fs::read_to_string(output_dir.join("productsApi.md")).unwrap();
        assert!(products.starts_with("# products\n"));
        assert!(products.contains("## GET /products"));
        assert!(!products.contains("/orders"));
        let _ = std::fs::remove_dir_all(&output_dir);
    }

    #[test]
    fn all_in_one_writes_single_file() {
        let doc = sample_doc();
        let output_dir = temp_dir("allinone");
        let config = Config {
            output: OutputConfig {
                directory: output_dir.clone(),
                formats: vec![OutputFormat::Markdown],
                all_in_one: true,
            },
            ..Default::default()
        };
        let files = generate_all(&doc, &config).unwrap();
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].path, output_dir.join("demo.md"));
        let content = std::fs::read_to_string(&files[0].path).unwrap();
        assert!(content.contains("## GET /orders"));
        assert!(content.contains("## GET /products"));
        let _ = std::fs::remove_dir_all(&output_dir);
    }
}
