use std::net::{IpAddr, SocketAddr};

use axum::{
    RequestPartsExt,
    extract::{ConnectInfo, FromRequestParts},
    http::{HeaderMap, HeaderName, StatusCode, request::Parts},
    response::{IntoResponse, Response},
};

use crate::AppState;

const X_FORWARDED_FOR: HeaderName = HeaderName::from_static("x-forwarded-for");

#[derive(Debug, thiserror::Error)]
pub enum IpExtractError {
    #[error("X-Forwarded-For header is missing")]
    MissingHeader,
    #[error("X-Forwarded-For value contains not only visible ASCII characters")]
    NonAscii,
    #[error("X-Forwarded-For value has an unexpected format")]
    InvalidFormat,
    #[error("ConnectInfo is missing")]
    MissingConnectInfo,
}

type Result<T> = std::result::Result<T, IpExtractError>;

impl IntoResponse for IpExtractError {
    fn into_response(self) -> Response {
        StatusCode::INTERNAL_SERVER_ERROR.into_response()
    }
}

pub struct ClientIp(pub IpAddr);

impl FromRequestParts<AppState> for ClientIp {
    type Rejection = IpExtractError;

    async fn from_request_parts(parts: &mut Parts, _state: &AppState) -> Result<Self> {
        let ip = extract_client_ip(parts).await?;

        Ok(ClientIp(ip))
    }
}

async fn extract_client_ip(parts: &mut Parts) -> Result<IpAddr> {
    // Leftmost IP from X-Forwarded-For can be spoofed,
    // but it's acceptable for our use case (logging only).
    // NOT suitable for: auth, rate limiting, geo-blocking
    match extract_ip_from_leftmost_x_forwarded(parts) {
        Err(_) => extract_ip_from_connect_info(parts).await,
        Ok(ip) => Ok(ip),
    }
}

fn extract_ip_from_leftmost_x_forwarded(parts: &mut Parts) -> Result<IpAddr> {
    let header_value = value_of_last_header(&parts.headers, &X_FORWARDED_FOR)?;
    ip_from_header_value(header_value)
}

async fn extract_ip_from_connect_info(parts: &mut Parts) -> Result<IpAddr> {
    let ConnectInfo(ip) = parts
        .extract::<ConnectInfo<SocketAddr>>()
        .await
        .map_err(|_| IpExtractError::MissingConnectInfo)?;

    Ok(ip.ip())
}

fn value_of_last_header<'a>(
    header_map: &'a HeaderMap,
    header_name: &HeaderName,
) -> Result<&'a str> {
    header_map
        .get_all(header_name)
        .into_iter()
        .next_back()
        .ok_or(IpExtractError::MissingHeader)?
        .to_str()
        .map_err(|_| IpExtractError::NonAscii)
}

fn ip_from_header_value(header_value: &str) -> Result<IpAddr> {
    header_value
        .split(',')
        .next()
        .ok_or(IpExtractError::InvalidFormat)?
        .trim()
        .parse()
        .map_err(|_| IpExtractError::InvalidFormat)
}
