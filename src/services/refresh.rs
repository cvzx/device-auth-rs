use sqlx::PgPool;

use crate::db::{devices_repo as devices, refresh_tokens_repo as refresh_tokens};
use crate::models::{AccessToken, AccessTokenClaims, RefreshToken};

use super::{
    build_token_pair,
    errors::{ServiceError, ServiceResult},
    revoke_access_token,
};

pub async fn refresh_tokens(
    pg_conn: PgPool,
    _redis_conn: deadpool_redis::Pool,
    claims: AccessTokenClaims,
    refresh_token: &str,
) -> ServiceResult<(AccessToken, RefreshToken)> {
    let mut tx = pg_conn.begin().await?;

    let (device_id, jti) = refresh_tokens::delete_by_token(&mut *tx, refresh_token)
        .await?
        .ok_or(ServiceError::InvalidRefreshToken)?;

    if jti != claims.jti {
        return Err(ServiceError::TokenMismatch);
    }

    let device = devices::find_by_id(&mut *tx, device_id)
        .await?
        .ok_or(ServiceError::DeviceNotFound(device_id))?;
    let device_id = device.id;

    let new_tokens = build_token_pair(&mut *tx, device).await?;

    revoke_access_token(&mut *tx, device_id, claims).await?;

    tx.commit().await?;

    Ok(new_tokens)
}
