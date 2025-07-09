use super::DatabaseResult;
use chrono::{DateTime, Utc};
use sqlx::PgExecutor;

// TODO: reimport to short path
use crate::models::device::{Device, NewDevice};

pub async fn find_by_id(conn: impl PgExecutor<'_>, id: i64) -> DatabaseResult<Option<Device>> {
    let device = sqlx::query_as!(
        Device,
        r#"
        SELECT
            id, brand, brand_model, device_uuid, serial_number, ethernet_mac_address, wifi_mac_address,
            device_id, consumer_id, country_code, firmware, ifa, ifa_type, iab_tc, consent_string,

            -- Can be simplified to * if we change these columns to not null
            new_user            as "new_user!",
            lma                 as "lma!",
            allow_refresh       as "allow_refresh!",
            current_sign_in_ip, last_sign_in_ip,

            -- Can be simplified to * if we change timestamp columns to timestampz
            current_sign_in_at  AT TIME ZONE 'UTC' as "current_sign_in_at: DateTime<Utc>",
            last_sign_in_at     AT TIME ZONE 'UTC' as "last_sign_in_at: DateTime<Utc>",
            created_at          AT TIME ZONE 'UTC' as "created_at!: DateTime<Utc>",
            updated_at          AT TIME ZONE 'UTC' as "updated_at!: DateTime<Utc>"
        FROM devices WHERE id = $1"#,
        id
    )
    .fetch_optional(conn)
    .await?;

    Ok(device)
}

pub async fn find_by_device_uuid(
    conn: impl PgExecutor<'_>,
    uuid: &str,
) -> DatabaseResult<Option<Device>> {
    let device = sqlx::query_as!(
        Device,
        r#"
        SELECT
            id, brand, brand_model, device_uuid, serial_number, ethernet_mac_address, wifi_mac_address,
            device_id, consumer_id, country_code, firmware, ifa, ifa_type, iab_tc, consent_string,

            -- Can be simplified to * if we change these columns to not null
            new_user            as "new_user!",
            lma                 as "lma!",
            allow_refresh       as "allow_refresh!",
            current_sign_in_ip, last_sign_in_ip,

            -- Can be simplified to * if we change timestamp columns to timestampz
            current_sign_in_at  AT TIME ZONE 'UTC' as "current_sign_in_at: DateTime<Utc>",
            last_sign_in_at     AT TIME ZONE 'UTC' as "last_sign_in_at: DateTime<Utc>",
            created_at          AT TIME ZONE 'UTC' as "created_at!: DateTime<Utc>",
            updated_at          AT TIME ZONE 'UTC' as "updated_at!: DateTime<Utc>"
        FROM devices WHERE device_uuid = $1"#,
        uuid
    )
    .fetch_optional(conn)
    .await?;

    Ok(device)
}

pub async fn upsert_device(conn: impl PgExecutor<'_>, device: NewDevice) -> DatabaseResult<Device> {
    let current_sign_in_at = device.current_sign_in_at.map(|t| t.naive_utc());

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
        current_sign_in_at,
        device.current_sign_in_ip,
    )
    .fetch_one(conn)
    .await?;

    Ok(device)
}
