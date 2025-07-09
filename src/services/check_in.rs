use sqlx::PgPool;

use crate::{
    db::devices_repo as devices,
    models::{AccessToken, NewDevice, RefreshToken},
};

use super::{errors::ServiceResult, tokens};

pub async fn check_in(
    pg_conn: PgPool,
    new_device: NewDevice,
) -> ServiceResult<(AccessToken, RefreshToken)> {
    let mut tx = pg_conn.begin().await?;

    let device = devices::upsert_device(&mut *tx, new_device).await?;
    let (access_token, refresh_token) = tokens::build_token_pair(&mut *tx, device).await?;

    tx.commit().await?;

    Ok((access_token, refresh_token))
}
