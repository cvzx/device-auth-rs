use axum::{
    extract::{Query, State},
    http::StatusCode,
    Json,
};
use axum_client_ip::ClientIp;
use chrono::Utc;

use crate::services;
use crate::{
    errors::{AppError, AuthError},
    extractors::ExpiredTokenAllowed,
    models::{
        AccessTokenClaims, CheckInRequest, DeviceResponse, NewDevice, RefreshRequest,
        TokensResponse,
    },
    AppState,
};

#[tracing::instrument(level = "debug", skip(app_state))]
pub async fn check_in_handler(
    State(app_state): State<AppState>,
    ClientIp(remote_ip): ClientIp,
    Json(request_body): Json<CheckInRequest>,
) -> Result<Json<TokensResponse>, AppError> {
    let new_device = NewDevice::from_params(request_body.device, Utc::now(), remote_ip);

    let tokens = services::check_in(app_state.pg_pool, app_state.redis_pool, new_device).await?;

    Ok(Json(TokensResponse::new(tokens)))
}

#[tracing::instrument(level = "debug", skip(app_state))]
pub async fn device_handler(
    State(app_state): State<AppState>,
    claims: AccessTokenClaims,
) -> Result<Json<DeviceResponse>, AppError> {
    let device = services::find_device(app_state.pg_pool, &claims).await?;

    Ok(Json(DeviceResponse::from(device)))
}

#[tracing::instrument(level = "debug", skip(app_state))]
pub async fn refresh_token_post_handler(
    State(app_state): State<AppState>,
    ExpiredTokenAllowed(claims): ExpiredTokenAllowed,
    Json(request_body): Json<RefreshRequest>,
) -> Result<Json<TokensResponse>, AppError> {
    let refresh_token = &request_body.refresh_token;

    if refresh_token.is_empty() {
        return Err(AppError::MissingRefreshToken);
    }

    let new_tokens = services::refresh_tokens(
        app_state.pg_pool,
        app_state.redis_pool,
        claims,
        refresh_token,
    )
    .await?;

    Ok(Json(TokensResponse::new(new_tokens)))
}

#[tracing::instrument(level = "debug", skip(app_state))]
pub async fn refresh_token_get_handler(
    State(app_state): State<AppState>,
    ExpiredTokenAllowed(claims): ExpiredTokenAllowed,
    Query(params): Query<RefreshRequest>,
) -> Result<Json<TokensResponse>, AppError> {
    let refresh_token = &params.refresh_token;

    if refresh_token.trim().is_empty() {
        return Err(AppError::MissingRefreshToken);
    }

    let new_tokens = services::refresh_tokens(
        app_state.pg_pool,
        app_state.redis_pool,
        claims,
        refresh_token,
    )
    .await?;

    Ok(Json(TokensResponse::new(new_tokens)))
}

#[tracing::instrument(level = "debug", skip(app_state))]
pub async fn logout_handler(
    State(app_state): State<AppState>,
    claims: AccessTokenClaims,
) -> Result<StatusCode, AppError> {
    services::revoke_access_token(&app_state.redis_pool, claims).await?;

    Ok(StatusCode::NO_CONTENT)
}

#[tracing::instrument(level = "debug", skip(_app_state))]
pub async fn ping_handler(
    State(_app_state): State<AppState>,
    _claims: AccessTokenClaims,
) -> Result<StatusCode, AuthError> {
    Ok(StatusCode::OK)
}
