use std::net::IpAddr;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

use super::access_token::AccessTokenClaims;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DeviceParams {
    pub brand: String,
    pub brand_model: String,
    pub device_uuid: String,
    pub serial_number: String,
    pub ethernet_mac_address: String,
    pub wifi_mac_address: Option<String>,
    pub device_id: Option<String>,
    pub consumer_id: Option<String>,
    pub country_code: Option<String>,
    pub firmware: Option<String>,
    pub ifa: Option<String>,
    pub ifa_type: Option<String>,
    pub iab_tc: Option<String>,
    pub consent_string: Option<String>,
    pub new_user: bool,
    pub lma: bool,
    pub allow_refresh: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct NewDevice {
    pub brand: String,
    pub brand_model: String,
    pub device_uuid: String,
    pub serial_number: String,
    pub ethernet_mac_address: String,
    pub wifi_mac_address: Option<String>,
    pub device_id: Option<String>,
    pub consumer_id: Option<String>,
    pub country_code: Option<String>,
    pub firmware: Option<String>,
    pub ifa: Option<String>,
    pub ifa_type: Option<String>,
    pub iab_tc: Option<String>,
    pub consent_string: Option<String>,
    pub new_user: bool,
    pub lma: bool,
    pub allow_refresh: bool,
    // tracking fields
    pub current_sign_in_at: Option<DateTime<Utc>>,
    pub last_sign_in_at: Option<DateTime<Utc>>,
    pub current_sign_in_ip: Option<String>,
    pub last_sign_in_ip: Option<String>,
}

impl NewDevice {
    pub fn from_params(
        params: DeviceParams,
        sign_in_at: DateTime<Utc>,
        sign_in_ip: IpAddr,
    ) -> NewDevice {
        NewDevice {
            brand: params.brand,
            brand_model: params.brand_model,
            device_uuid: params.device_uuid,
            serial_number: params.serial_number,
            ethernet_mac_address: params.ethernet_mac_address,
            wifi_mac_address: params.wifi_mac_address,
            device_id: params.device_id,
            consumer_id: params.consumer_id,
            country_code: params.country_code,
            firmware: params.firmware,
            ifa: params.ifa,
            ifa_type: params.ifa_type,
            iab_tc: params.iab_tc,
            consent_string: params.consent_string,
            new_user: params.new_user,
            lma: params.lma,
            allow_refresh: params.allow_refresh,
            current_sign_in_at: Some(sign_in_at),
            last_sign_in_at: None,
            current_sign_in_ip: Some(sign_in_ip.to_string()),
            last_sign_in_ip: None,
        }
    }

    pub fn default_from_claims(claims: AccessTokenClaims) -> NewDevice {
        NewDevice {
            brand: claims.brand,
            brand_model: claims.brand_model,
            device_uuid: claims.device_uuid,
            device_id: claims.device_id,
            consumer_id: claims.consumer_id,
            country_code: claims.country_code,
            firmware: claims.firmware,
            ifa: claims.ifa,
            ifa_type: claims.ifa_type,
            lma: claims.lma,
            iab_tc: claims.iab_tc,
            new_user: claims.new_user,
            consent_string: claims.consent_string,
            serial_number: "undefined_serial_number".to_string(),
            ethernet_mac_address: "undefined_ethernet_mac_address".to_string(),
            wifi_mac_address: None,
            current_sign_in_at: None,
            last_sign_in_at: None,
            current_sign_in_ip: None,
            last_sign_in_ip: None,
            allow_refresh: true,
        }
    }
}

#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct Device {
    pub brand: String,
    pub brand_model: String,
    pub device_uuid: String,
    pub serial_number: String,
    pub ethernet_mac_address: String,
    pub wifi_mac_address: Option<String>,
    pub device_id: Option<String>,
    pub consumer_id: Option<String>,
    pub country_code: Option<String>,
    pub firmware: Option<String>,
    pub ifa: Option<String>,
    pub ifa_type: Option<String>,
    pub iab_tc: Option<String>,
    pub consent_string: Option<String>,
    pub new_user: bool,
    pub lma: bool,
    pub allow_refresh: bool,
    // tracking fields
    pub current_sign_in_at: Option<DateTime<Utc>>,
    pub last_sign_in_at: Option<DateTime<Utc>>,
    pub current_sign_in_ip: Option<String>,
    pub last_sign_in_ip: Option<String>,
    //persistante fields
    pub id: DeviceId,
    pub updated_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct DeviceResponse {
    pub brand: String,
    pub brand_model: String,
    pub device_uuid: String,
    pub serial_number: String,
    pub ethernet_mac_address: String,
    pub wifi_mac_address: Option<String>,
    pub device_id: Option<String>,
    pub consumer_id: Option<String>,
    pub country_code: Option<String>,
    pub firmware: Option<String>,
    pub ifa: Option<String>,
    pub ifa_type: Option<String>,
    pub iab_tc: Option<String>,
    pub consent_string: Option<String>,
    pub new_user: bool,
    pub lma: bool,
}

impl From<Device> for DeviceResponse {
    fn from(device: Device) -> DeviceResponse {
        DeviceResponse {
            brand: device.brand,
            brand_model: device.brand_model,
            device_uuid: device.device_uuid,
            serial_number: device.serial_number,
            ethernet_mac_address: device.ethernet_mac_address,
            wifi_mac_address: device.wifi_mac_address,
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

#[derive(sqlx::Type, Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
pub struct DeviceId(pub i64);

impl From<i64> for DeviceId {
    fn from(value: i64) -> Self {
        Self(value)
    }
}

impl std::fmt::Display for DeviceId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}
