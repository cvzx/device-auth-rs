use axum::{
    extract::{Query, State},
    http::{Response, StatusCode},
    response::IntoResponse,
    Json,
};
use axum_client_ip::ClientIp;
use axum_extra::{
    headers::{authorization::Bearer, Authorization},
    TypedHeader,
};
use chrono::{Duration, Utc};
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation};
use rand::{rngs::OsRng, TryRngCore};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::{PgPool, PgTransaction};
use std::collections::HashMap;

use crate::models::{
    device::{Device, DeviceParams, NewDevice},
    refresh_token::{NewRefreshToken, RefreshToken},
    AccessToken, AccessTokenClaims, EncodedRefreshToken, TokensResponse,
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

#[axum::debug_handler]
pub async fn check_in_handler(
    State(conn): State<PgPool>,
    ClientIp(remote_ip): ClientIp,
    Json(request): Json<CheckInRequest>,
) -> Result<Json<TokensResponse>, StatusCode> {
    let new_device = NewDevice::from_params(request.device, Utc::now(), remote_ip);

    let device = devices::upsert_device(&conn, new_device)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let (access_token, refresh_token) = generate_tokens(conn, device)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let response = TokensResponse::new(access_token, refresh_token);

    Ok(Json(response))
}

async fn generate_tokens(conn: PgPool, device: Device) -> AppResult<(AccessToken, RefreshToken)> {
    let device_id = device.id;
    let claims = AccessTokenClaims::from_device(device);

    let access_token = encode_access_token(claims)?;
    let refresh_token = NewRefreshToken {
        token: sha256_random_hex(16),
        jti: access_token.jwt_id.clone(),
        exp: access_token.expires_at,
        device_id,
    };
    let refresh_token = tokens::insert_refresh_token(&conn, refresh_token).await?;

    Ok((access_token, refresh_token))
}

fn encode_access_token(claims: AccessTokenClaims) -> AppResult<AccessToken> {
    let enc_key = EncodingKey::from_secret(SECRET.as_ref());
    let token = jsonwebtoken::encode(&Header::default(), &claims, &enc_key)
        .map_err(|_| AppError::TokenEncodingError)?;

    Ok(AccessToken {
        token,
        jwt_id: secure_random_hex(16),
        expires_at: Utc::now() + Duration::seconds(TTL as i64),
        ttl: TTL,
    })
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

//fn decode_token(auth_token: &str) -> AppResult<AccessTokenClaims> {
//    let decoding_key = DecodingKey::from_secret(SECRET.as_ref());
//
//    decode::<AccessTokenClaims>(
//        auth_token,
//        &decoding_key,
//        &Validation::new(Algorithm::HS256),
//    )
//    .map(|token_data| token_data.claims)
//    .map_err(|_| AppError::AccessTokenInvalid)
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
