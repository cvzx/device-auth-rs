use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

use super::device::DeviceId;

#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct NewBlacklistedToken {
    pub jti: String,
    pub device_id: DeviceId,
    pub exp: u64,
    pub effective_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlacklistedToken {
    pub id: i64,
    pub jti: String,
    pub device_id: DeviceId,
    pub exp: DateTime<Utc>,
    pub effective_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
