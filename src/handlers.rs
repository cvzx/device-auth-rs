use axum::{
    extract::{Query, State},
    http::StatusCode,
    Json,
};
use axum_client_ip::{ClientIp, RightmostXForwardedFor};
use axum_extra::{
    headers::{authorization::Bearer, Authorization},
    TypedHeader,
};
use chrono::{Duration, Utc};
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation};
use rand::{rngs::OsRng, TryRngCore};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::{Acquire, PgConnection, PgExecutor, PgPool, Postgres, Transaction};

use crate::models::{
    access_token::{AccessToken, AccessTokenClaims},
    blacklisted_token::NewBlacklistedToken,
    device::{Device, DeviceParams, DeviceResponse, NewDevice},
    refresh_token::{NewRefreshToken, RefreshToken},
    TokensResponse,
};
use crate::{
    db::blacklisted_tokens_repo as blacklisted_tokens,
    db::devices_repo as devices,
    db::refresh_tokens_repo as refresh_tokens,
    errors::{AppError, AppResult},
};

// TODO: to config
static SECRET: &'static str = "my-secret-key";
static TTL: u64 = 31536000;
static LONG_TTL: u64 = 31536000;
static BLACKLISTED_TOKEN_GRACEFUL: u64 = 60;
static ISSUER: &'static str = "TEST_ISSUER";

#[derive(Debug, Deserialize, Serialize)]
pub struct CheckInRequest {
    pub device: DeviceParams,
}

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
pub async fn device_handler(
    State(conn): State<PgPool>,
    TypedHeader(access_token): TypedHeader<Authorization<Bearer>>,
) -> Result<Json<DeviceResponse>, AppError> {
    let access_token = access_token.token();

    let mut tx = conn.begin().await?;

    let claims = authenticate(&mut *tx, access_token).await?;
    let device = find_device(&mut tx, &claims).await?;

    tx.commit().await?;

    Ok(Json(DeviceResponse::from(device)))
}

async fn find_device(conn: &mut PgConnection, claims: &AccessTokenClaims) -> AppResult<Device> {
    if let Some(device) = devices::find_by_device_uuid(&mut *conn, &claims.device_uuid).await? {
        Ok(device)
    } else {
        // TODO: This solution is to migrate current device information.
        // It should be removed after all tokens have been migrated.
        let new_device = NewDevice::from_claims(
            claims.clone(),
            "undefined_serial_number",
            "undefined_ethernet_mac_address",
        );
        let device = devices::upsert_device(&mut *conn, new_device).await?;

        Ok(device)
    }
}

#[derive(Debug, Deserialize, Serialize)]
pub struct RefreshRequest {
    pub refresh_token: String,
}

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

pub async fn logout_handler(
    State(conn): State<PgPool>,
    TypedHeader(access_token): TypedHeader<Authorization<Bearer>>,
) -> Result<StatusCode, AppError> {
    let access_token = access_token.token();

    let mut tx = conn.begin().await?;

    let claims = authenticate(&conn, access_token).await?;
    let device = find_device(&mut tx, &claims).await?;
    revoke_access_token(&mut *tx, claims, &device).await?;

    tx.commit().await?;

    Ok(StatusCode::OK)
}

async fn refresh_tokens(
    conn: PgPool,
    access_token: &str,
    refresh_token: &str,
) -> AppResult<(AccessToken, RefreshToken)> {
    if refresh_token.is_empty() {
        return Err(AppError::MissingRefreshToken);
    }
    let claims = authenticate(&conn, access_token).await?;

    let mut tx = conn.begin().await?;

    let device = devices::find_by_device_uuid(&conn, &claims.device_uuid)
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

async fn authenticate(
    conn: impl PgExecutor<'_>,
    access_token: &str,
) -> AppResult<AccessTokenClaims> {
    let claims = decode_token(&access_token)?;

    if blacklisted_tokens::find_effective_by_jti(conn, &claims.jti)
        .await?
        .is_some()
    {
        return Err(AppError::AccessTokenInvalid);
    }

    Ok(claims)
}

fn decode_token(access_token: &str) -> AppResult<AccessTokenClaims> {
    let dec_key = DecodingKey::from_secret(SECRET.as_ref());
    let decoded_token = jsonwebtoken::decode::<AccessTokenClaims>(
        access_token,
        &dec_key,
        &Validation::new(Algorithm::HS256),
    )
    .map(|token_data| token_data.claims)
    .map_err(|_| AppError::AccessTokenInvalid)?;

    Ok(decoded_token)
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

    let claims = AccessTokenClaims::from_device(device, jti.clone(), iss.clone(), iat, exp);
    let enc_key = EncodingKey::from_secret(SECRET.as_ref());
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
