//! Command-line argument definitions (`cargo smart-doc <subcommand>`)

use std::path::PathBuf;

use clap::{Parser, Subcommand};
use smart_doc_core::config::OutputFormat;

/// cargo smart-doc: generate API documentation for Rust web projects
#[derive(Debug, Parser)]
#[command(
    name = "cargo-smart-doc",
    bin_name = "cargo smart-doc",
    version,
    about = "Generate API documentation for Rust web projects (Markdown / HTML / OpenAPI / Postman)"
)]
pub struct Cli {
    /// Path to the configuration file (TOML)
    #[arg(short, long, global = true, default_value = "smart-doc.toml")]
    pub config: PathBuf,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Initialize the smart-doc.toml configuration file
    Init(InitArgs),
    /// Generate API documentation (and update the baseline snapshot)
    Generate(GenerateArgs),
    /// Start a local documentation server for live browsing
    Serve(ServeArgs),
    /// Watch source files and regenerate documentation on change
    Watch(WatchArgs),
    /// Check API documentation completeness (missing docs, duplicate routes, ...)
    Check,
    /// Detect API compatibility changes against the baseline snapshot
    Diff(DiffArgs),
}

#[derive(Debug, clap::Args)]
pub struct InitArgs {
    /// Overwrite the configuration file if it already exists
    #[arg(short, long)]
    pub force: bool,
}

#[derive(Debug, clap::Args)]
pub struct GenerateArgs {
    /// Only generate the given formats: markdown, html, openapi, postman (repeatable)
    #[arg(short, long = "format")]
    pub formats: Vec<OutputFormat>,

    /// Override the output directory from the config
    #[arg(short, long)]
    pub output_dir: Option<PathBuf>,

    /// Override the framework from the config: axum | actix | custom | auto
    #[arg(long)]
    pub framework: Option<String>,
}

#[derive(Debug, clap::Args)]
pub struct ServeArgs {
    /// Listen port
    #[arg(short, long, default_value_t = 9000)]
    pub port: u16,

    /// Listen address
    #[arg(long, default_value = "127.0.0.1")]
    pub host: String,
}

#[derive(Debug, clap::Args)]
pub struct WatchArgs {
    /// Polling interval in milliseconds
    #[arg(short, long, default_value_t = 1000)]
    pub interval: u64,
}

#[derive(Debug, clap::Args)]
pub struct DiffArgs {
    /// Path to the baseline snapshot (defaults to smart-doc-snapshot.json in the output directory)
    #[arg(short, long)]
    pub baseline: Option<PathBuf>,
}
