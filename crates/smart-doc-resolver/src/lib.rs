//! smart-doc-resolver: type resolution, symbol table and module path derivation

pub mod generic;
pub mod module;
pub mod symbol;
pub mod types;

pub use symbol::SymbolTable;
pub use types::to_type_ref;
