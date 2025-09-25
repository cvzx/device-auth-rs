use crate::db::{devices_repo as devices, refresh_tokens_repo as refresh_tokens};
use crate::models::{AccessToken, NewDevice, RefreshToken};
use crate::AppState;

use super::{errors::ServiceResult, tokens};

pub async fn check_in(
    state: AppState,
    new_device: NewDevice,
) -> ServiceResult<(AccessToken, RefreshToken)> {
    let pg_pool = &state.pg_pool;
    let jwt_config = &state.settings.jwt;

    let mut tx = pg_pool.begin().await?;

    let device = devices::upsert_device(&mut *tx, new_device).await?;

    refresh_tokens::delete_by_device(&mut *tx, device.id).await?;

    let (access_token, refresh_token) =
        tokens::create_token_pair(&mut *tx, device, jwt_config).await?;

    tx.commit().await?;

    Ok((access_token, refresh_token))
}
