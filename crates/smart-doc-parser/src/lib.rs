//! smart-doc-parser: syn-based source scanning and syntax extraction

pub mod ast;
pub mod attribute;
pub mod comment;
pub mod scanner;
pub mod serde_attr;

pub use scanner::{ScannedFile, Scanner};
