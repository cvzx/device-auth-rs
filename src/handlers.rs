use std::sync::LazyLock;

use axum::{
    extract::{FromRequestParts, Query, State},
    http::{request::Parts, StatusCode},
    Json, RequestPartsExt,
};
use axum_client_ip::ClientIp;
use axum_extra::{
    headers::{authorization::Bearer, Authorization},
    TypedHeader,
};
use chrono::Utc;
use deadpool_redis::redis::AsyncCommands;
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Validation};

use crate::{
    errors::{AppError, AuthError},
    models::{
        AccessTokenClaims, CheckInRequest, DeviceResponse, NewDevice, RefreshRequest,
        TokensResponse,
    },
    services::{
        check_in::check_in, device::find_device, refresh::refresh_tokens,
        revoke::revoke_access_token,
    },
    AppState,
};

// 7 days
pub static REFRESH_TOKEN_TTL: u64 = 604_800;
//static BLACKLISTED_TOKEN_GRACEFUL: u64 = 60;
pub static ISSUER: &'static str = "TEST_ISSUER";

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
    claims: AccessTokenClaims,
) -> Result<Json<DeviceResponse>, AppError> {
    let device = find_device(app_state.pg_pool, &claims).await?;

    Ok(Json(DeviceResponse::from(device)))
}

#[tracing::instrument(err)]
pub async fn refresh_token_post_handler(
    State(app_state): State<AppState>,
    AllowExpiredToken(claims): AllowExpiredToken,
    Json(request_body): Json<RefreshRequest>,
) -> Result<Json<TokensResponse>, AppError> {
    let refresh_token = &request_body.refresh_token;

    if refresh_token.is_empty() {
        return Err(AppError::MissingRefreshToken);
    }

    let new_tokens = refresh_tokens(
        app_state.pg_pool,
        app_state.redis_pool,
        claims,
        refresh_token,
    )
    .await?;

    Ok(Json(TokensResponse::new(new_tokens)))
}

#[tracing::instrument(err)]
pub async fn refresh_token_get_handler(
    State(app_state): State<AppState>,
    AllowExpiredToken(claims): AllowExpiredToken,
    Query(params): Query<RefreshRequest>,
) -> Result<Json<TokensResponse>, AppError> {
    let refresh_token = &params.refresh_token;

    if refresh_token.is_empty() {
        return Err(AppError::MissingRefreshToken);
    }

    let new_tokens = refresh_tokens(
        app_state.pg_pool,
        app_state.redis_pool,
        claims,
        refresh_token,
    )
    .await?;

    Ok(Json(TokensResponse::new(new_tokens)))
}

#[tracing::instrument(err)]
pub async fn logout_handler(
    State(app_state): State<AppState>,
    claims: AccessTokenClaims,
) -> Result<StatusCode, AppError> {
    revoke_access_token(app_state.redis_pool, &claims).await?;

    Ok(StatusCode::NO_CONTENT)
}

#[tracing::instrument(err)]
pub async fn ping_handler(
    State(app_state): State<AppState>,
    _claims: AccessTokenClaims,
) -> Result<StatusCode, AuthError> {
    Ok(StatusCode::OK)
}

pub struct JwtConfig {
    pub issuer: String,
    pub ttl: u64,
    pub long_ttl: u64,
    pub refresh_token_ttl: u64,
    pub keys: Keys,
}

pub struct Keys {
    pub encoding: EncodingKey,
    pub decoding: DecodingKey,
}

impl Keys {
    fn new(secret: &[u8]) -> Self {
        Self {
            encoding: EncodingKey::from_secret(secret),
            decoding: DecodingKey::from_secret(secret),
        }
    }
}

pub static JWT_CONFIG: LazyLock<JwtConfig> = LazyLock::new(|| {
    let secret = std::env::var("JWT_SECRET").expect("JWT_SECRET must be set");
    let issuer = std::env::var("ISSUER").expect("ISSUER must be set");
    let ttl = std::env::var("JWT_TTL")
        .expect("JWT_TTL must be set")
        .parse::<u64>()
        .expect("Incorrect JWT_TTL value");
    let long_ttl = std::env::var("JWT_LONG_TTL")
        .expect("JWT_LONG_TTL must be set")
        .parse::<u64>()
        .expect("Incorrect JWT_LONG_TTL value");
    let refresh_token_ttl = std::env::var("REFRESH_TOKEN_TTL")
        .expect("REFRESH_TOKEN_TTL must be set")
        .parse::<u64>()
        .expect("Incorrect REFRESH_TOKEN_TTL value");

    JwtConfig {
        issuer,
        ttl,
        long_ttl,
        refresh_token_ttl,
        keys: Keys::new(secret.as_bytes()),
    }
});

impl FromRequestParts<AppState> for AccessTokenClaims {
    type Rejection = AuthError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let TypedHeader(Authorization(bearer)) = parts
            .extract::<TypedHeader<Authorization<Bearer>>>()
            .await
            .map_err(|_| AuthError::InvalidToken)?;

        let mut validation = Validation::new(Algorithm::HS256);
        // TODO: ISSUE can be optional in origin service
        validation.set_issuer(&[&JWT_CONFIG.issuer]);
        let token_data = jsonwebtoken::decode::<AccessTokenClaims>(
            bearer.token(),
            &JWT_CONFIG.keys.decoding,
            &validation,
        )
        .map_err(|_| AuthError::InvalidToken)?;

        let claims = token_data.claims;

        check_in_blacklist(&state.redis_pool, &claims.jti).await?;

        Ok(claims)
    }
}

pub struct AllowExpiredToken(AccessTokenClaims);

impl FromRequestParts<AppState> for AllowExpiredToken {
    type Rejection = AuthError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let TypedHeader(Authorization(bearer)) = parts
            .extract::<TypedHeader<Authorization<Bearer>>>()
            .await
            .map_err(|_| AuthError::InvalidToken)?;

        let mut validation = Validation::new(Algorithm::HS256);
        validation.set_issuer(&[&JWT_CONFIG.issuer]);
        validation.validate_exp = false;

        let token_data = jsonwebtoken::decode::<AccessTokenClaims>(
            bearer.token(),
            &JWT_CONFIG.keys.decoding,
            &validation,
        )
        .map_err(|_| AuthError::InvalidToken)?;

        let claims = token_data.claims;

        check_in_blacklist(&state.redis_pool, &claims.jti).await?;

        Ok(AllowExpiredToken(claims))
    }
}

async fn check_in_blacklist(conn: &deadpool_redis::Pool, jti: &str) -> Result<(), AuthError> {
    let mut conn = conn.get().await?;

    let key = format!("blacklist:jti:{}", jti);
    if conn.exists(key).await? {
        return Err(AuthError::InvalidToken);
    }

    Ok(())
}
