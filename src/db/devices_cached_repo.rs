use bincode::config::standard;
use bincode::serde::decode_from_slice;
use deadpool_redis::redis::AsyncCommands;
use sqlx::PgExecutor;

use super::{devices_repo, DatabaseResult};

use crate::models::{device::DeviceId, Device};

const DEVICE_CACHE_TTL: u64 = 3600;

pub async fn fetch_by_id(
    pg_conn: impl PgExecutor<'_>,
    redis_conn: &deadpool_redis::Pool,
    id: DeviceId,
) -> DatabaseResult<Option<Device>> {
    let mut conn = redis_conn.get().await?;
    let key = format!("devices:id:{}", id.0);

    let bytes_opt: Option<Vec<u8>> = conn.get(&key).await?;
    if let Some(bytes) = bytes_opt {
        let (device, _) = decode_from_slice(&bytes, standard())?;

        return Ok(Some(device));
    }

    let device_opt = devices_repo::find_by_id(pg_conn, id).await?;
    if let Some(device) = &device_opt {
        let device = device.clone();
        let key = key.clone();

        tokio::spawn(async move {
            if let Err(e) = cache_device(conn, device, &key).await {
                tracing::error!("Failed to cache device in Redis {}", e);
            }
        });
    }

    Ok(device_opt)
}

async fn cache_device(
    mut conn: deadpool_redis::Connection,
    device: Device,
    caching_key: &str,
) -> DatabaseResult<()> {
    let encoded = bincode::serde::encode_to_vec(device, standard())?;
    let _: () = conn.set_ex(caching_key, encoded, DEVICE_CACHE_TTL).await?;

    Ok(())
}
