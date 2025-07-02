use axum::{
    extract::{Query, State},
    response::IntoResponse,
    Json,
};
use axum_client_ip::ClientIp;
use axum_extra::{
    headers::{authorization::Bearer, Authorization},
    TypedHeader,
};
use chrono::Utc;
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation};
use rand::{rngs::OsRng, TryRngCore};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::{PgExecutor, PgPool};
use std::collections::HashMap;

use crate::models::{
    access_token::{AccessToken, AccessTokenClaims},
    device::{Device, DeviceParams, DeviceResponse, NewDevice},
    refresh_token::{NewRefreshToken, RefreshToken},
    TokensResponse,
};
use crate::{
    db::devices_repo as devices,
    db::refresh_tokens_repo as tokens,
    errors::{AppError, AppResult},
};

// TODO: to config
static SECRET: &'static str = "my-secret-key";
static TTL: u64 = 900;
static LONG_TTL: u64 = 31536000;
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
    let (access_token, refresh_token) = generate_tokens(&mut *tx, device).await?;
    let response = TokensResponse::new(access_token, refresh_token);
    tx.commit().await?;

    Ok(Json(response))
}

pub async fn device_handler(
    State(conn): State<PgPool>,
    TypedHeader(access_token): TypedHeader<Authorization<Bearer>>,
) -> Result<Json<DeviceResponse>, AppError> {
    let access_token = access_token.token();
    let claims = decode_token(access_token)?;
    let device_response = devices::find_by_device_uuid(&conn, &claims.device_uuid)
        .await?
        .map(DeviceResponse::from)
        .ok_or_else(|| AppError::DeviceNotFound)?;

    Ok(Json(device_response))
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

async fn generate_tokens(
    conn: impl PgExecutor<'_>,
    device: Device,
) -> AppResult<(AccessToken, RefreshToken)> {
    let device_id = device.id;
    let access = build_access_token(device)?;
    let refresh = build_refresh_token(conn, access.jti.clone(), access.exp, device_id).await?;

    Ok((access, refresh))
}

fn build_access_token(device: Device) -> AppResult<AccessToken> {
    let enc_key = EncodingKey::from_secret(SECRET.as_ref());
    let jti = secure_random_hex(16);
    let iss = ISSUER.to_string();
    let iat = Utc::now().timestamp() as u64;
    let exp = iat + TTL;

    let claims = AccessTokenClaims::from_device(device, jti.clone(), iss.clone(), iat, exp);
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
    let refresh_token = NewRefreshToken {
        token: sha256_random_hex(16),
        jti,
        exp,
        device_id,
    };

    let token = tokens::insert_refresh_token(conn, refresh_token).await?;

    Ok(token)
}

pub async fn refresh_token_handler(
    TypedHeader(auth_token): TypedHeader<Authorization<Bearer>>,
    Query(mut params): Query<HashMap<String, String>>,
) -> impl IntoResponse {
    //let auth_token = auth_token.token();
    //// TODO: remove .expect
    //let refresh_token = params
    //    .remove("refresh_token")
    //    .expect("refresh token not found");
    //
    //match refresh_tokens(auth_token, refresh_token) {
    //    Ok(response) => Json(response).into_response(),
    //    Err(_) => StatusCode::UNAUTHORIZED.into_response(),
    //}

    "TODO".to_string()
}

//pub fn refresh_tokens(auth_token: &str, refresh_token: String) -> AppResult<TokensResponse> {
//    if refresh_token.is_empty() {
//        return Err(AppError::MissingRefreshToken);
//    }
//    let decoded_token = decode_token(auth_token)?;
//    // TODO: revoke existing token (put to blacklist)
//
//    encode_token(decoded_token)
//}

//pub fn encode_claims(claims: AccessTokenClaims) -> AppResult<String> {
//    let encoding_key = EncodingKey::from_secret(SECRET.as_ref());
//    encode(&Header::default(), &claims, &encoding_key).map_err(|_| AppError::TokenEncodingError)
//}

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
