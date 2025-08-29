use std::collections::HashMap;

use axum::extract::{FromRequestParts, Query};
use axum::http::request::Parts;
use axum::RequestPartsExt;
use axum_extra::headers::{authorization::Bearer, Authorization};
use axum_extra::TypedHeader;
use jsonwebtoken::{Algorithm, DecodingKey, Validation};

use crate::errors::AuthError;
use crate::models::AccessTokenClaims;
use crate::AppState;
use crate::{config::JwtConfig, db::access_tokens_repo as access_tokens};

impl FromRequestParts<AppState> for AccessTokenClaims {
    type Rejection = AuthError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let redis_pool = &state.redis_pool;
        let decoding_key = &state.jwt_config.keys.decoding;
        let JwtConfig {
            issuer,
            verify_expiration,
            ..
        } = &state.jwt_config;

        let token = extract_token(parts).await?;

        let mut validation = Validation::new(Algorithm::HS256);
        if let Some(issuer) = issuer {
            validation.set_issuer(&[issuer]);
        }
        validation.validate_exp = *verify_expiration;

        let claims = validate_token(redis_pool, token, decoding_key, validation).await?;

        Ok(claims)
    }
}

pub struct ExpiredTokenAllowed(pub AccessTokenClaims);

impl FromRequestParts<AppState> for ExpiredTokenAllowed {
    type Rejection = AuthError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let redis_pool = &state.redis_pool;
        let issuer = &state.jwt_config.issuer;
        let decoding_key = &state.jwt_config.keys.decoding;

        let token = extract_token(parts).await?;

        let mut validation = Validation::new(Algorithm::HS256);
        validation.validate_exp = false;
        if let Some(issuer) = issuer {
            validation.set_issuer(&[issuer]);
        }

        let claims = validate_token(redis_pool, token, decoding_key, validation).await?;

        Ok(ExpiredTokenAllowed(claims))
    }
}

async fn extract_token(parts: &mut Parts) -> Result<String, AuthError> {
    match extract_token_from_header(parts).await {
        Err(_) => extract_token_from_query_params(parts).await,
        Ok(token) => Ok(token),
    }
}

async fn extract_token_from_header(parts: &mut Parts) -> Result<String, AuthError> {
    let TypedHeader(Authorization(bearer)) = parts
        .extract::<TypedHeader<Authorization<Bearer>>>()
        .await
        .map_err(|_| AuthError::MissingAccessToken)?;

    Ok(bearer.token().to_owned())
}

async fn extract_token_from_query_params(parts: &mut Parts) -> Result<String, AuthError> {
    let Query(mut params) = parts
        // TODO: there is some optimizaiton to no parse to HashMap
        .extract::<Query<HashMap<String, String>>>()
        .await
        .map_err(|_| AuthError::MissingAccessToken)?;

    let token = params
        .remove("access_token")
        .ok_or_else(|| AuthError::MissingAccessToken)?;

    Ok(token)
}

async fn validate_token(
    conn: &deadpool_redis::Pool,
    token: String,
    decoding_key: &DecodingKey,
    validation: Validation,
) -> Result<AccessTokenClaims, AuthError> {
    let token_data = jsonwebtoken::decode::<AccessTokenClaims>(&token, decoding_key, &validation)
        .map_err(|_| AuthError::InvalidToken)?;

    let claims = token_data.claims;

    // TODO: should bypass if database error?
    if access_tokens::is_token_blacklisted(conn, &claims.jti).await? {
        return Err(AuthError::TokenBlacklisted);
    }

    Ok(claims)
}
