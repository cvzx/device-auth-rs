use crate::{
    db::devices_repo as devices,
    models::{AccessTokenClaims, Device, NewDevice},
};

use super::errors::ServiceResult;

pub async fn find_device(conn: sqlx::PgPool, claims: &AccessTokenClaims) -> ServiceResult<Device> {
    let mut conn = conn.begin().await?;

    let device = if let Some(device) =
        devices::find_by_device_uuid(&mut *conn, &claims.device_uuid).await?
    {
        device
    } else {
        // TODO: This solution is to migrate current device information.
        // It should be removed after all tokens have been migrated.
        let new_device = NewDevice::default_from_claims(claims.clone());

        devices::upsert_device(&mut *conn, new_device).await?
    };

    conn.commit().await?;

    Ok(device)
}
