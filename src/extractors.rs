use std::collections::HashMap;

use axum::{
    body::Bytes,
    extract::{FromRequestParts, Query},
    http::request::Parts,
    Json, RequestPartsExt,
};
use axum_extra::{
    headers::{authorization::Bearer, Authorization},
    TypedHeader,
};
use jsonwebtoken::{Algorithm, Validation};

use crate::config::JWT_CONFIG;
use crate::db::access_tokens_repo as access_tokens;
use crate::errors::AuthError;
use crate::models::AccessTokenClaims;
use crate::AppState;

impl FromRequestParts<AppState> for AccessTokenClaims {
    type Rejection = AuthError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let token = extract_token(parts).await?;

        let mut validation = Validation::new(Algorithm::HS256);
        // TODO: ISSUE can be optional in origin service
        validation.set_issuer(&[&JWT_CONFIG.issuer]);

        let claims = validate_token(&state.redis_pool, token, validation).await?;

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
        let token = extract_token(parts).await?;

        let mut validation = Validation::new(Algorithm::HS256);
        validation.set_issuer(&[&JWT_CONFIG.issuer]);
        validation.validate_exp = false;

        let claims = validate_token(&state.redis_pool, token, validation).await?;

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
    validation: Validation,
) -> Result<AccessTokenClaims, AuthError> {
    let token_data =
        jsonwebtoken::decode::<AccessTokenClaims>(&token, &JWT_CONFIG.keys.decoding, &validation)
            .map_err(|_| AuthError::InvalidToken)?;

    let claims = token_data.claims;

    if access_tokens::is_token_blacklisted(conn, &claims.jti).await? {
        return Err(AuthError::TokenBlacklisted);
    }

    Ok(claims)
}
