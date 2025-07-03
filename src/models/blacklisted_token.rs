use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct NewBlacklistedToken {
    pub jti: String,
    pub device_id: i64,
    pub exp: u64,
    pub effective_at: DateTime<Utc>,
}

#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct BlacklistedToken {
    pub id: i64,
    pub jti: String,
    pub device_id: i64,
    pub exp: DateTime<Utc>,
    pub effective_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
