// examples/actix-demo/src/models/entity/base.rs

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Base entity fields shared by persisted models (flattened via `#[serde(flatten)]`)
#[derive(Debug, Serialize, Deserialize)]
pub struct BaseEntity {
    /// Record ID
    pub id: i64,
    /// Creation time (RFC 3339)
    pub created_at: DateTime<Utc>,
    /// Last update time (RFC 3339)
    pub updated_at: DateTime<Utc>,
}
