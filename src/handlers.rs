use axum::{extract::Query, http::StatusCode, response::IntoResponse, Json};
use axum_extra::{
    headers::{authorization::Bearer, Authorization},
    TypedHeader,
};
use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use rand::{rngs::OsRng, TryRngCore};
use sha2::{Digest, Sha256};
use std::collections::HashMap;

use crate::error::{AppError, AppResult};
use crate::models::{AuthTokenClaims, RefreshTokenResponse};

// TODO: to config
static SECRET: &'static str = "my-secret-key";
static TTL: i64 = 900;
static LONG_TTL: i64 = 31536000;

pub async fn refresh_token_handler(
    TypedHeader(auth_token): TypedHeader<Authorization<Bearer>>,
    Query(mut params): Query<HashMap<String, String>>,
) -> impl IntoResponse {
    let auth_token = auth_token.token();
    // TODO: remove .expect
    let refresh_token = params
        .remove("refresh_token")
        .expect("refresh token not found");

    match refresh_tokens(auth_token, refresh_token) {
        Ok(response) => Json(response).into_response(),
        Err(_) => StatusCode::UNAUTHORIZED.into_response(),
    }
}

pub async fn create_token_handler() -> impl IntoResponse {
    let now = chrono::Utc::now().timestamp();

    let claims = AuthTokenClaims {
        device_uuid: "550e8400-e29b-41d4-a716-446655440000".to_string(),
        device_id: "iPhone15,2".to_string(),
        consumer_id: "user_12345".to_string(),
        country_code: "US".to_string(),
        brand: "Apple".to_string(),
        new_user: false,
        brand_model: "iPhone 14 Pro".to_string(),
        firmware: "16.5.1".to_string(),
        ifa: "00000000-0000-0000-0000-000000000000".to_string(),
        ifa_type: "IDFA".to_string(),
        lma: true,
        iab_tc: "COwAdDQOwAdDQAfANBENAPCgAOBAhAAAAOYgE".to_string(),
        consent_string: "CO7-jcIO7-jcIAHABBENApCIAP_AAH_AAAAAHTtQNf_X9fb".to_string(),
        jti: "a1b2c3d4e5f6789".to_string(),
        iss: "your-app.com".to_string(),
        iat: now,
        exp: now + 3600, // +1 час
    };

    match encode_claims(claims) {
        Ok(token) => Json(token).into_response(),
        Err(_) => StatusCode::UNAUTHORIZED.into_response(),
    }
}

pub fn refresh_tokens(auth_token: &str, refresh_token: String) -> AppResult<RefreshTokenResponse> {
    if refresh_token.is_empty() {
        return Err(AppError::MissingRefreshToken);
    }
    let decoded_token = decode_token(auth_token)?;
    // TODO: revoke existing token (put to blacklist)

    encode_token(decoded_token)
}

fn encode_token(claims: AuthTokenClaims) -> AppResult<RefreshTokenResponse> {
    // TODO: need logic for pick LONG_TTL as well
    let ttl = TTL;
    let exp = chrono::Utc::now().timestamp() + ttl;

    let auth_token = encode_claims(claims)?;
    let refresh_token = sha256_random_hex(16);
    // TODO: jti will be used when save refresh token to DB
    let jti = secure_random_hex(16);

    Ok(RefreshTokenResponse {
        access_token: auth_token,
        refresh_token,
        expires_in: ttl,
        expires_at: exp,
        token_type: "Bearer".to_string(),
    })
}

fn decode_token(auth_token: &str) -> AppResult<AuthTokenClaims> {
    let decoding_key = DecodingKey::from_secret(SECRET.as_ref());

    decode::<AuthTokenClaims>(
        auth_token,
        &decoding_key,
        &Validation::new(Algorithm::HS256),
    )
    .map(|token_data| token_data.claims)
    .map_err(|_| AppError::AuthTokenInvalid)
}

pub fn encode_claims(claims: AuthTokenClaims) -> AppResult<String> {
    let encoding_key = EncodingKey::from_secret(SECRET.as_ref());
    encode(&Header::default(), &claims, &encoding_key).map_err(|_| AppError::AuthTokenEncodingError)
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
