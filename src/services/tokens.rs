use sqlx::PgExecutor;

use crate::{
    db::refresh_tokens_repo as refresh_tokens,
    models::{AccessToken, AccessTokenClaims, Device, NewRefreshToken, RefreshToken},
};

use crate::handlers::{ISSUER, LONG_TTL, REFRESH_TOKEN_TTL, SECRET, TTL};
use crate::utils;

use super::errors::ServiceResult;

pub async fn build_token_pair(
    conn: impl PgExecutor<'_>,
    device: Device,
) -> ServiceResult<(AccessToken, RefreshToken)> {
    let device_id = device.id;

    let new_access_token = build_access_token(device)?;
    let new_refresh_token = build_refresh_token(conn, &new_access_token, device_id).await?;

    Ok((new_access_token, new_refresh_token))
}

fn build_access_token(device: Device) -> ServiceResult<AccessToken> {
    let jti = utils::secure_random_hex(16);
    let iss = ISSUER.to_string();
    let iat = chrono::Utc::now().timestamp() as u64;
    let exp = iat + if device.allow_refresh { TTL } else { LONG_TTL };
    let enc_key = jsonwebtoken::EncodingKey::from_secret(SECRET);

    let claims = AccessTokenClaims::from_device(device, jti, Some(iss), iat, exp);

    let header = jsonwebtoken::Header::default();
    let token = jsonwebtoken::encode(&header, &claims, &enc_key)?;

    let new_access_token = AccessToken::from_claims(claims, token);

    Ok(new_access_token)
}

async fn build_refresh_token(
    conn: impl PgExecutor<'_>,
    access_token: &AccessToken,
    device_id: i64,
) -> ServiceResult<RefreshToken> {
    let token = utils::sha256_random_hex(16);

    let new_refresh_token = NewRefreshToken {
        token,
        jti: access_token.jti.clone(),
        exp: access_token.iat + REFRESH_TOKEN_TTL,
        device_id,
    };

    let new_refresh_token = refresh_tokens::insert(conn, new_refresh_token).await?;

    Ok(new_refresh_token)
}
