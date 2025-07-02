use chrono::{DateTime, Utc};
use device::Device;
use refresh_token::RefreshToken;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

pub mod device;
pub mod refresh_token;

// TODO: do we really need all those Serialize/Deserialize?
#[derive(Debug, Serialize, Deserialize)]
pub struct AccessToken {
    pub token: String,
    pub jwt_id: String,
    pub expires_at: DateTime<Utc>,
    pub ttl: u64,
}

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

pub struct EncodedRefreshToken(pub String);

#[derive(Debug, Serialize, Deserialize)]
pub struct AccessTokenClaims {
    pub device_uuid: String,
    pub device_id: Option<String>,
    pub consumer_id: Option<String>,
    pub country_code: Option<String>,
    pub brand: String,
    pub new_user: bool,
    pub brand_model: String,
    pub firmware: Option<String>,
    pub ifa: Option<String>,
    pub ifa_type: Option<String>,
    pub lma: bool,
    pub iab_tc: Option<String>,
    pub consent_string: Option<String>,
}

impl AccessTokenClaims {
    pub fn from_device(device: Device) -> AccessTokenClaims {
        AccessTokenClaims {
            brand: device.brand,
            brand_model: device.brand_model,
            device_uuid: device.device_uuid,
            device_id: device.device_id,
            consumer_id: device.consumer_id,
            country_code: device.country_code,
            firmware: device.firmware,
            ifa: device.ifa,
            ifa_type: device.ifa_type,
            iab_tc: device.iab_tc,
            consent_string: device.consent_string,
            new_user: device.new_user,
            lma: device.lma,
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TokensResponse {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_in: u64,
    pub expires_at: DateTime<Utc>,
    pub token_type: String,
}

impl TokensResponse {
    pub fn new(access_token: AccessToken, refresh_token: RefreshToken) -> TokensResponse {
        TokensResponse {
            access_token: access_token.token,
            refresh_token: refresh_token.token,
            expires_in: access_token.ttl,
            expires_at: access_token.expires_at,
            token_type: "Bearer".to_string(),
        }
    }
}
