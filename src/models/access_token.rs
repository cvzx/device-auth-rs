use serde::{Deserialize, Serialize};

use super::device::Device;

#[derive(Debug, Serialize, Deserialize)]
pub struct AccessToken {
    pub token: String,
    pub jti: String,
    pub iss: Option<String>,
    pub iat: u64,
    pub exp: u64,
}

impl AccessToken {
    pub fn from_claims(claims: AccessTokenClaims, token: String) -> AccessToken {
        AccessToken {
            token,
            jti: claims.jti,
            iss: claims.iss,
            iat: claims.iat,
            exp: claims.exp,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccessTokenClaims {
    pub brand: String,
    pub brand_model: String,
    pub device_uuid: String,
    pub device_id: Option<String>,
    pub consumer_id: Option<String>,
    pub country_code: Option<String>,
    pub firmware: Option<String>,
    pub ifa: Option<String>,
    pub ifa_type: Option<String>,
    pub lma: bool,
    pub iab_tc: Option<String>,
    pub new_user: bool,
    pub consent_string: Option<String>,

    // JWT required claims
    pub jti: String,
    pub iss: Option<String>,
    pub iat: u64,
    pub exp: u64,
}

impl AccessTokenClaims {
    pub fn from_device(
        device: Device,
        jti: String,
        iss: Option<String>,
        iat: u64,
        exp: u64,
    ) -> AccessTokenClaims {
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
            jti,
            iss,
            iat,
            exp,
        }
    }
}
