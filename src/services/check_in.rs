use deadpool_redis::redis::AsyncCommands;
use sqlx::PgPool;

use crate::{
    db::devices_repo as devices,
    db::refresh_tokens_repo as refresh_tokens,
    models::{AccessToken, Device, NewDevice, RefreshToken},
};

use super::{errors::ServiceResult, tokens};

pub async fn check_in(
    pg_conn: PgPool,
    redis_conn: deadpool_redis::Pool,
    new_device: NewDevice,
) -> ServiceResult<(AccessToken, RefreshToken)> {
    let mut tx = pg_conn.begin().await?;

    let device = devices::upsert_device(&mut *tx, new_device).await?;

    // delete existing tokens for this device
    refresh_tokens::delete_by_device(&mut *tx, device.id).await?;

    // TODO: better move out from transaction imo
    set_device_in_redis(&redis_conn, &device).await?;
    let (access_token, refresh_token) = tokens::build_token_pair(&mut *tx, device).await?;

    tx.commit().await?;

    Ok((access_token, refresh_token))
}

pub async fn set_device_in_redis(
    conn: &deadpool_redis::Pool,
    device: &Device,
) -> ServiceResult<()> {
    let mut conn = conn.get().await?;

    let key = format!("devices:id:{}", device.id);
    let encoded = bincode::serde::encode_to_vec(device, bincode::config::standard())?;

    let _: () = conn.set_ex(key, encoded, 3600).await?;

    Ok(())
}
