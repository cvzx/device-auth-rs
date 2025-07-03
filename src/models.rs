use access_token::AccessToken;
use chrono::{DateTime, Utc};
use refresh_token::RefreshToken;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

pub mod access_token;
pub mod blacklisted_token;
pub mod device;
pub mod refresh_token;

#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct BlacklistedToken {
    pub id: i64,
    pub jti: String,
    pub device_id: i64,
    pub exp: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub effective_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TokensResponse {
    pub access_token: String,
    pub refresh_token: String,
    pub iat: u64,
    pub exp: u64,
    pub token_type: String,
}

impl TokensResponse {
    pub fn new(access_token: AccessToken, refresh_token: RefreshToken) -> TokensResponse {
        TokensResponse {
            access_token: access_token.token,
            refresh_token: refresh_token.token,
            iat: access_token.iat,
            exp: access_token.exp,
            token_type: "Bearer".to_string(),
        }
    }
}
