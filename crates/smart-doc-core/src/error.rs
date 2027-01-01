use thiserror::Error;

/// Unified result type
pub type Result<T> = std::result::Result<T, Error>;

/// Unified error type for smart-doc-rust
#[derive(Debug, Error)]
pub enum Error {
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),

    #[error("config error: {0}")]
    Config(String),

    #[error("parse error in {file}: {message}")]
    Parse { file: String, message: String },

    #[error("resolve error: {0}")]
    Resolve(String),

    #[error("framework error: {0}")]
    Framework(String),

    #[error("generate error: {0}")]
    Generate(String),
}
