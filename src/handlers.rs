use axum::{
    extract::{Query, State},
    http::StatusCode,
    Json,
};
use axum_client_ip::ClientIp;
use axum_extra::{
    headers::{authorization::Bearer, Authorization},
    TypedHeader,
};
use chrono::{Duration, Utc};
use jsonwebtoken::{EncodingKey, Header};
use rand::{rngs::OsRng, TryRngCore};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::{PgConnection, PgExecutor, PgPool};

use crate::{
    db::blacklisted_tokens_repo as blacklisted_tokens,
    db::devices_repo as devices,
    db::refresh_tokens_repo as refresh_tokens,
    errors::{AppError, AppResult},
};
use crate::{
    models::{
        access_token::{AccessToken, AccessTokenClaims},
        blacklisted_token::NewBlacklistedToken,
        device::{Device, DeviceParams, DeviceResponse, NewDevice},
        refresh_token::{NewRefreshToken, RefreshToken},
        TokensResponse,
    },
    services::authenticate::authenticate,
};

// TODO: to config
pub static SECRET: &'static [u8; 13] = b"my-secret-key";
static TTL: u64 = 31536000;
static LONG_TTL: u64 = 31536000;
static BLACKLISTED_TOKEN_GRACEFUL: u64 = 60;
pub static ISSUER: &'static str = "TEST_ISSUER";

#[derive(Debug, Deserialize, Serialize)]
pub struct CheckInRequest {
    pub device: DeviceParams,
}

#[tracing::instrument(err)]
pub async fn check_in_handler(
    State(conn): State<PgPool>,
    ClientIp(remote_ip): ClientIp,
    Json(request_body): Json<CheckInRequest>,
) -> Result<Json<TokensResponse>, AppError> {
    let new_device = NewDevice::from_params(request_body.device, Utc::now(), remote_ip);

    let mut tx = conn.begin().await?;

    let device = devices::upsert_device(&mut *tx, new_device).await?;
    let (access_token, refresh_token) = build_tokens(&mut *tx, device).await?;

    tx.commit().await?;

    Ok(Json(TokensResponse::new(access_token, refresh_token)))
}

#[axum::debug_handler]
#[tracing::instrument(err)]
pub async fn device_handler(
    State(conn): State<PgPool>,
    TypedHeader(access_token): TypedHeader<Authorization<Bearer>>,
) -> Result<Json<DeviceResponse>, AppError> {
    let access_token = access_token.token();

    let mut tx = conn.begin().await?;

    let claims = authenticate(&mut *tx, access_token, true).await?;
    let device = find_device(&mut tx, &claims).await?;

    tx.commit().await?;

    Ok(Json(DeviceResponse::from(device)))
}

#[derive(Debug, Deserialize, Serialize)]
pub struct RefreshRequest {
    pub refresh_token: String,
}

#[tracing::instrument(err)]
pub async fn refresh_token_post_handler(
    State(conn): State<PgPool>,
    TypedHeader(access_token): TypedHeader<Authorization<Bearer>>,
    Json(request_body): Json<RefreshRequest>,
) -> Result<Json<TokensResponse>, AppError> {
    let access_token = access_token.token();
    let refresh_token = &request_body.refresh_token;
    if refresh_token.is_empty() {
        return Err(AppError::MissingRefreshToken);
    }

    let (access_token, refresh_token) = refresh_tokens(conn, access_token, refresh_token).await?;

    Ok(Json(TokensResponse::new(access_token, refresh_token)))
}

#[tracing::instrument(err)]
pub async fn refresh_token_get_handler(
    State(conn): State<PgPool>,
    TypedHeader(access_token): TypedHeader<Authorization<Bearer>>,
    Query(params): Query<RefreshRequest>,
) -> Result<Json<TokensResponse>, AppError> {
    let access_token = access_token.token();
    let refresh_token = &params.refresh_token;

    if refresh_token.is_empty() {
        return Err(AppError::MissingRefreshToken);
    }

    let (access_token, refresh_token) = refresh_tokens(conn, access_token, refresh_token).await?;

    Ok(Json(TokensResponse::new(access_token, refresh_token)))
}

#[tracing::instrument(err)]
pub async fn logout_handler(
    State(conn): State<PgPool>,
    TypedHeader(access_token): TypedHeader<Authorization<Bearer>>,
) -> Result<StatusCode, AppError> {
    let access_token = access_token.token();

    let mut tx = conn.begin().await?;

    let claims = authenticate(&conn, access_token, true).await?;
    let device = find_device(&mut tx, &claims).await?;

    revoke_access_token(&mut *tx, claims, &device).await?;

    tx.commit().await?;

    Ok(StatusCode::NO_CONTENT)
}

#[tracing::instrument(err)]
pub async fn ping_handler(
    State(conn): State<PgPool>,
    TypedHeader(access_token): TypedHeader<Authorization<Bearer>>,
) -> Result<StatusCode, AppError> {
    let access_token = access_token.token();
    authenticate(&conn, access_token, true).await?;

    Ok(StatusCode::OK)
}

async fn find_device(conn: &mut PgConnection, claims: &AccessTokenClaims) -> AppResult<Device> {
    if let Some(device) = devices::find_by_device_uuid(&mut *conn, &claims.device_uuid).await? {
        Ok(device)
    } else {
        // TODO: This solution is to migrate current device information.
        // It should be removed after all tokens have been migrated.
        let new_device = NewDevice::default_from_claims(claims.clone());
        let device = devices::upsert_device(&mut *conn, new_device).await?;

        Ok(device)
    }
}

async fn refresh_tokens(
    conn: PgPool,
    access_token: &str,
    refresh_token: &str,
) -> AppResult<(AccessToken, RefreshToken)> {
    if refresh_token.is_empty() {
        return Err(AppError::MissingRefreshToken);
    }

    let mut tx = conn.begin().await?;

    let claims = authenticate(&mut *tx, access_token, false).await?;
    let device = devices::find_by_device_uuid(&mut *tx, &claims.device_uuid)
        .await?
        .ok_or_else(|| AppError::DeviceNotFound)?;

    if !refresh_tokens::delete(&mut *tx, device.id, refresh_token).await? {
        return Err(AppError::RefreshTokenInvalid);
    }
    revoke_access_token(&mut *tx, claims, &device).await?;

    let tokens = build_tokens(&mut *tx, device).await?;

    tx.commit().await?;

    Ok(tokens)
}

async fn build_tokens(
    conn: impl PgExecutor<'_>,
    device: Device,
) -> AppResult<(AccessToken, RefreshToken)> {
    let device_id = device.id;
    let access = build_access_token(device)?;
    let refresh = build_refresh_token(conn, access.jti.clone(), access.exp, device_id).await?;

    Ok((access, refresh))
}

fn build_access_token(device: Device) -> AppResult<AccessToken> {
    let jti = secure_random_hex(16);
    let iss = ISSUER.to_string();
    let iat = Utc::now().timestamp() as u64;
    let exp = iat + if device.allow_refresh { TTL } else { LONG_TTL };

    let claims = AccessTokenClaims::from_device(device, jti.clone(), Some(iss.clone()), iat, exp);
    let enc_key = EncodingKey::from_secret(SECRET);
    let token = jsonwebtoken::encode(&Header::default(), &claims, &enc_key)?;

    Ok(AccessToken {
        token,
        jti,
        iss,
        iat,
        exp,
    })
}

async fn build_refresh_token(
    conn: impl PgExecutor<'_>,
    jti: String,
    exp: u64,
    device_id: i64,
) -> AppResult<RefreshToken> {
    let new_refresh_token = NewRefreshToken {
        token: sha256_random_hex(16),
        jti,
        exp,
        device_id,
    };

    let token = refresh_tokens::insert(conn, new_refresh_token).await?;

    Ok(token)
}

async fn revoke_access_token(
    conn: impl PgExecutor<'_>,
    claims: AccessTokenClaims,
    device: &Device,
) -> AppResult<()> {
    let new_blacklisted_token = NewBlacklistedToken {
        device_id: device.id,
        jti: claims.jti,
        exp: claims.exp,
        effective_at: Utc::now() + Duration::seconds(BLACKLISTED_TOKEN_GRACEFUL as i64),
    };
    blacklisted_tokens::insert(conn, new_blacklisted_token).await?;

    Ok(())
}

fn secure_random_hex(byte_length: usize) -> String {
    let mut bytes = vec![0u8; byte_length];
    OsRng.try_fill_bytes(&mut bytes).unwrap();

    hex::encode(bytes)
}

fn sha256_random_hex(byte_length: usize) -> String {
    let mut bytes = vec![0u8; byte_length];
    OsRng.try_fill_bytes(&mut bytes).unwrap();

    hex::encode(Sha256::digest(&bytes))
}
