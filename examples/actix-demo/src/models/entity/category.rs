// examples/actix-demo/src/models/entity/category.rs

use serde::{Deserialize, Serialize};

/// Category node (self-referencing tree model)
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Category {
    /// Category ID
    pub id: i64,
    /// Display name
    pub name: String,
    /// Parent category ID, `null` for root nodes
    pub parent_id: Option<i64>,
    /// Child categories
    pub children: Vec<Category>,
}
