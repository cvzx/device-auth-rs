use deadpool_redis::redis::AsyncCommands;
use sqlx::PgPool;

use crate::{
    db::{devices_repo as devices, refresh_tokens_repo as refresh_tokens},
    models::{AccessToken, AccessTokenClaims, Device, RefreshToken},
};

use super::{
    check_in::set_device_in_redis,
    errors::{ServiceError, ServiceResult},
    revoke, tokens,
};

pub async fn refresh_tokens(
    pg_conn: PgPool,
    redis_conn: deadpool_redis::Pool,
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

    let device = match find_device_in_redis(&redis_conn, device_id).await? {
        Some(device) => device,
        None => {
            let device = devices::find_by_id(&mut *tx, device_id)
                .await?
                .ok_or(ServiceError::DeviceNotFound(device_id))?;

            set_device_in_redis(&redis_conn, &device).await?;

            device
        }
    };

    let new_tokens = tokens::build_token_pair(&mut *tx, device).await?;

    revoke::revoke_access_token(redis_conn, &claims).await?;

    tx.commit().await?;

    Ok(new_tokens)
}

use bincode::config::standard;
use bincode::serde::decode_from_slice;

async fn find_device_in_redis(
    conn: &deadpool_redis::Pool,
    device_id: i64,
) -> ServiceResult<Option<Device>> {
    let mut conn = conn.get().await?;

    let key = format!("devices:id:{}", device_id);
    let bytes_opt: Option<Vec<u8>> = conn.get(key).await?;

    let device_opt = bytes_opt
        .map(|bytes| decode_from_slice(&bytes, standard()).map(|(device, _)| device))
        .transpose()?;

    Ok(device_opt)
}
