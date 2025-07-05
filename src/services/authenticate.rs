use jsonwebtoken::{Algorithm, DecodingKey, Validation};
use sqlx::PgExecutor;

use crate::{
    db::blacklisted_tokens_repo as blacklisted_tokens,
    handlers::{ISSUER, SECRET},
    models::access_token::AccessTokenClaims,
};

use super::errors::{ServiceError, ServiceResult};

pub async fn authenticate(
    conn: impl PgExecutor<'_>,
    access_token: &str,
    verify: bool,
) -> ServiceResult<AccessTokenClaims> {
    let claims = if verify {
        decode(&access_token)?
    } else {
        decode_insecure(&access_token)?
    };

    if is_blacklisted(conn, &claims.jti).await? {
        return Err(ServiceError::AuthenticationError);
    }

    Ok(claims)
}

fn decode(token: &str) -> ServiceResult<AccessTokenClaims> {
    let mut validation = Validation::new(Algorithm::HS256);
    validation.set_issuer(&[ISSUER]);

    let key = DecodingKey::from_secret(SECRET);
    let claims = jsonwebtoken::decode(token, &key, &validation)?.claims;

    Ok(claims)
}

fn decode_insecure(token: &str) -> ServiceResult<AccessTokenClaims> {
    let mut validation = Validation::new(Algorithm::HS256);
    validation.insecure_disable_signature_validation();
    validation.validate_exp = false;
    validation.validate_nbf = false;

    let key = DecodingKey::from_secret(SECRET);
    let claims = jsonwebtoken::decode(token, &key, &validation)?.claims;

    Ok(claims)
}

async fn is_blacklisted(conn: impl PgExecutor<'_>, jti: &str) -> ServiceResult<bool> {
    Ok(blacklisted_tokens::find_effective_by_jti(conn, jti)
        .await?
        .is_some())
}
