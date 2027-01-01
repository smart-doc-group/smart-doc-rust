// examples/actix-demo/src/models/dto/files.rs

use serde::Deserialize;

/// Path parameters for file version endpoints
#[derive(Debug, Deserialize)]
pub struct FileVersionPath {
    /// File ID
    pub file_id: i64,
    /// File version, e.g. `v2`
    pub version: String,
}
