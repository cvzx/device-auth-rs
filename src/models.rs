use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct AuthTokenClaims {
    pub device_uuid: String,
    pub device_id: String,
    pub consumer_id: String,
    pub country_code: String,
    pub brand: String,
    pub new_user: bool,
    pub brand_model: String,
    pub firmware: String,
    pub ifa: String,
    pub ifa_type: String,
    pub lma: bool,
    pub iab_tc: String,
    pub consent_string: String,
    pub jti: String,
    pub iss: String,
    pub iat: i64,
    pub exp: i64,
}

#[derive(Debug, Serialize)]
pub struct RefreshTokenResponse {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_in: i64,
    pub expires_at: i64,
    pub token_type: String,
}
