use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct NewRefreshToken {
    pub token: String,
    pub jti: String,
    pub exp: DateTime<Utc>,
    pub device_id: i64,
}

#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct RefreshToken {
    pub id: i64,
    pub token: String,
    pub jti: String,
    pub exp: DateTime<Utc>,
    pub device_id: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
