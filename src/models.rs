use serde::{Deserialize, Serialize};

pub mod access_token;
pub mod blacklisted_token;
pub mod device;
pub mod refresh_token;

pub use access_token::{AccessToken, AccessTokenClaims};
pub use blacklisted_token::{BlacklistedToken, NewBlacklistedToken};
pub use device::{Device, DeviceParams, DeviceResponse, NewDevice};
pub use refresh_token::{NewRefreshToken, RefreshToken};

#[derive(Debug, Deserialize, Serialize)]
pub struct CheckInRequest {
    pub device: DeviceParams,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct RefreshRequest {
    pub refresh_token: String,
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
    pub fn new(tokens: (AccessToken, RefreshToken)) -> TokensResponse {
        let (access_token, refresh_token) = tokens;

        TokensResponse {
            access_token: access_token.token,
            refresh_token: refresh_token.token,
            iat: access_token.iat,
            exp: access_token.exp,
            token_type: "Bearer".to_string(),
        }
    }
}
