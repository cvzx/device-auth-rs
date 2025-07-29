use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

use super::device::DeviceId;

#[derive(Debug, Clone)]
pub struct NewRefreshToken {
    pub token: String,
    pub jti: String,
    pub exp: u64,
    pub device_id: DeviceId,
}

#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct RefreshToken {
    pub id: i64,
    pub token: String,
    pub jti: String,
    pub exp: DateTime<Utc>,
    pub device_id: DeviceId,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
