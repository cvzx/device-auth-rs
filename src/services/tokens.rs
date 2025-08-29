use jsonwebtoken::Header;
use sqlx::PgExecutor;

use crate::config::JwtConfig;
use crate::db::access_tokens_repo as access_tokens;
use crate::db::refresh_tokens_repo as refresh_tokens;
use crate::models::{
    AccessToken, AccessTokenClaims, Device, DeviceId, NewRefreshToken, RefreshToken,
};
use crate::utils::{secure_random_hex, sha256_random_hex};

use super::errors::ServiceResult;

pub async fn create_token_pair(
    conn: impl PgExecutor<'_>,
    device: Device,
    jwt_config: &JwtConfig,
) -> ServiceResult<(AccessToken, RefreshToken)> {
    let device_id = device.id;

    let new_access_token = create_access_token(device, jwt_config)?;
    let new_refresh_token =
        create_refresh_token(conn, &new_access_token, device_id, jwt_config).await?;

    Ok((new_access_token, new_refresh_token))
}

pub async fn revoke_access_token(
    conn: &deadpool_redis::Pool,
    claims: AccessTokenClaims,
    jwt_config: &JwtConfig,
) -> ServiceResult<()> {
    access_tokens::blacklist_token(conn, claims, jwt_config).await?;

    Ok(())
}

fn create_access_token(device: Device, jwt_config: &JwtConfig) -> ServiceResult<AccessToken> {
    let encoding_key = &jwt_config.keys.encoding;
    let jti = secure_random_hex(16);
    let iss = jwt_config.issuer.clone();
    let iat = chrono::Utc::now().timestamp() as u64;

    let exp = iat
        + if device.allow_refresh {
            jwt_config.ttl
        } else {
            jwt_config.long_ttl
        };

    let claims = AccessTokenClaims::from_device(device, jti, iss, iat, exp);
    let token = jsonwebtoken::encode(&Header::default(), &claims, encoding_key)?;
    let new_access_token = AccessToken::from_claims(claims, token);

    Ok(new_access_token)
}

async fn create_refresh_token(
    conn: impl PgExecutor<'_>,
    access_token: &AccessToken,
    device_id: DeviceId,
    jwt_config: &JwtConfig,
) -> ServiceResult<RefreshToken> {
    let new_refresh_token = NewRefreshToken {
        device_id,
        jti: access_token.jti.clone(),
        exp: access_token.iat + jwt_config.refresh_token_ttl,
        token: sha256_random_hex(16),
    };

    let new_refresh_token = refresh_tokens::insert(conn, new_refresh_token).await?;

    Ok(new_refresh_token)
}
