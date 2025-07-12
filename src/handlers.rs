use axum::{
    extract::{FromRequestParts, Query, State},
    http::{request::Parts, StatusCode},
    Json,
};
use axum_client_ip::ClientIp;
use axum_extra::{
    headers::{authorization::Bearer, Authorization},
    TypedHeader,
};
use chrono::Utc;
use serde::{Deserialize, Serialize};

use crate::{
    errors::AppError,
    models::{DeviceParams, DeviceResponse, NewDevice, TokensResponse},
    services::{
        authenticate::authenticate, check_in::check_in, device::find_device,
        refresh::refresh_tokens, revoke::revoke_access_token,
    },
    AppState,
};

// TODO: to config
pub static SECRET: &'static [u8; 13] = b"my-secret-key";
pub static TTL: u64 = 250;
pub static LONG_TTL: u64 = 31536000;

// 7 days
pub static REFRESH_TOKEN_TTL: u64 = 604_800;
//static BLACKLISTED_TOKEN_GRACEFUL: u64 = 60;
pub static ISSUER: &'static str = "TEST_ISSUER";

#[derive(Debug, Deserialize, Serialize)]
pub struct CheckInRequest {
    pub device: DeviceParams,
}

#[tracing::instrument(err)]
pub async fn check_in_handler(
    State(app_state): State<AppState>,
    ClientIp(remote_ip): ClientIp,
    Json(request_body): Json<CheckInRequest>,
) -> Result<Json<TokensResponse>, AppError> {
    let new_device = NewDevice::from_params(request_body.device, Utc::now(), remote_ip);

    let tokens = check_in(app_state.pg_pool, new_device).await?;

    Ok(Json(TokensResponse::new(tokens)))
}

#[axum::debug_handler]
#[tracing::instrument(err)]
pub async fn device_handler(
    State(app_state): State<AppState>,
    TypedHeader(access_token): TypedHeader<Authorization<Bearer>>,
) -> Result<Json<DeviceResponse>, AppError> {
    let access_token = access_token.token();
    let claims = authenticate(app_state.redis_pool, access_token, true).await?;

    let device = find_device(app_state.pg_pool, &claims).await?;

    Ok(Json(DeviceResponse::from(device)))
}

#[derive(Debug, Deserialize, Serialize)]
pub struct RefreshRequest {
    pub refresh_token: String,
}

#[tracing::instrument(err)]
pub async fn refresh_token_post_handler(
    State(app_state): State<AppState>,
    TypedHeader(access_token): TypedHeader<Authorization<Bearer>>,
    Json(request_body): Json<RefreshRequest>,
) -> Result<Json<TokensResponse>, AppError> {
    let access_token = access_token.token();
    let refresh_token = &request_body.refresh_token;

    if refresh_token.is_empty() {
        return Err(AppError::MissingRefreshToken);
    }

    let new_tokens = refresh_tokens(
        app_state.pg_pool,
        app_state.redis_pool,
        access_token,
        refresh_token,
    )
    .await?;

    Ok(Json(TokensResponse::new(new_tokens)))
}

#[tracing::instrument(err)]
pub async fn refresh_token_get_handler(
    State(app_state): State<AppState>,
    TypedHeader(access_token): TypedHeader<Authorization<Bearer>>,
    Query(params): Query<RefreshRequest>,
) -> Result<Json<TokensResponse>, AppError> {
    let access_token = access_token.token();
    let refresh_token = &params.refresh_token;

    if refresh_token.is_empty() {
        return Err(AppError::MissingRefreshToken);
    }

    let new_tokens = refresh_tokens(
        app_state.pg_pool,
        app_state.redis_pool,
        access_token,
        refresh_token,
    )
    .await?;

    Ok(Json(TokensResponse::new(new_tokens)))
}

#[tracing::instrument(err)]
pub async fn logout_handler(
    State(app_state): State<AppState>,
    TypedHeader(access_token): TypedHeader<Authorization<Bearer>>,
) -> Result<StatusCode, AppError> {
    let access_token = access_token.token();

    let claims = authenticate(app_state.redis_pool.clone(), access_token, true).await?;

    revoke_access_token(app_state.redis_pool, &claims).await?;

    Ok(StatusCode::NO_CONTENT)
}

#[tracing::instrument(err)]
pub async fn ping_handler(
    State(app_state): State<AppState>,
    AuthToken(access_token): AuthToken,
) -> Result<StatusCode, AppError> {
    authenticate(app_state.redis_pool, &access_token, true).await?;

    Ok(StatusCode::OK)
}

pub struct AuthToken(pub String);

impl<S> FromRequestParts<S> for AuthToken
where
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let TypedHeader(Authorization(bearer)) =
            TypedHeader::<Authorization<Bearer>>::from_request_parts(parts, state)
                .await
                .map_err(|_| AppError::MissingAccessToken)?;

        Ok(AuthToken(bearer.token().to_string()))
    }
}
