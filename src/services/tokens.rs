use chrono::{Duration, Utc};
use jsonwebtoken::Header;
use sqlx::PgConnection;
use sqlx::{PgExecutor, PgPool};

use crate::config::JWT_CONFIG;
use crate::db::access_tokens_repo as access_tokens;
use crate::db::devices_repo;
use crate::db::refresh_tokens_repo as refresh_tokens;
use crate::models::device::DeviceId;
use crate::models::{
    AccessToken, AccessTokenClaims, Device, NewBlacklistedToken, NewRefreshToken, RefreshToken,
};
use crate::utils::{secure_random_hex, sha256_random_hex};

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

pub async fn revoke_access_token(
    conn: impl PgExecutor<'_>,
    device_id: DeviceId,
    claims: AccessTokenClaims,
) -> ServiceResult<()> {
    let new_blacklisted_token = NewBlacklistedToken {
        device_id,
        jti: claims.jti,
        exp: claims.exp,
        effective_at: Utc::now(), // + Duration::seconds(60 as i64),
    };

    access_tokens::blacklist_token(conn, new_blacklisted_token).await?;

    Ok(())
}

fn build_access_token(device: Device) -> ServiceResult<AccessToken> {
    let jti = secure_random_hex(16);
    let iss = JWT_CONFIG.issuer.clone();
    let iat = chrono::Utc::now().timestamp() as u64;

    let exp = iat
        + if device.allow_refresh {
            JWT_CONFIG.ttl
        } else {
            JWT_CONFIG.long_ttl
        };

    let claims = AccessTokenClaims::from_device(device, jti, Some(iss), iat, exp);
    let token = jsonwebtoken::encode(&Header::default(), &claims, &JWT_CONFIG.keys.encoding)?;
    let new_access_token = AccessToken::from_claims(claims, token);

    Ok(new_access_token)
}

async fn build_refresh_token(
    conn: impl PgExecutor<'_>,
    access_token: &AccessToken,
    device_id: DeviceId,
) -> ServiceResult<RefreshToken> {
    let new_refresh_token = NewRefreshToken {
        device_id,
        jti: access_token.jti.clone(),
        exp: access_token.iat + JWT_CONFIG.refresh_token_ttl,
        token: sha256_random_hex(16),
    };

    let new_refresh_token = refresh_tokens::insert(conn, new_refresh_token).await?;

    Ok(new_refresh_token)
}
