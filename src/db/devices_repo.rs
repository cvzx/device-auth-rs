use super::DatabaseResult;
use sqlx::{Acquire, Postgres};

// TODO: reimport to short path
use crate::models::device::{Device, NewDevice};

pub async fn find_by_device_uuid<'a, A>(conn: A, uuid: &str) -> DatabaseResult<Option<Device>>
where
    A: Acquire<'a, Database = Postgres>,
{
    let mut conn = conn.acquire().await?;
    let device = sqlx::query_as!(Device, "SELECT * FROM devices WHERE device_uuid = $1", uuid)
        .fetch_optional(&mut *conn)
        .await?;

    Ok(device)
}

pub async fn upsert_device<'a, A>(conn: A, device: NewDevice) -> DatabaseResult<Device>
where
    A: Acquire<'a, Database = Postgres>,
{
    let mut conn = conn.acquire().await?;
    let device = sqlx::query_file_as!(
        Device,
        "src/db/queries/upsert_device.sql",
        device.brand,
        device.brand_model,
        device.device_uuid,
        device.serial_number,
        device.ethernet_mac_address,
        device.wifi_mac_address,
        device.device_id,
        device.consumer_id,
        device.country_code,
        device.firmware,
        device.ifa,
        device.ifa_type,
        device.iab_tc,
        device.consent_string,
        device.new_user,
        device.lma,
        device.allow_refresh,
        device.current_sign_in_at,
        device.current_sign_in_ip,
    )
    .fetch_one(&mut *conn)
    .await?;

    Ok(device)
}
