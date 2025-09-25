use crate::db::{devices_cached_repo as devices, refresh_tokens_repo as refresh_tokens};
use crate::models::{AccessToken, AccessTokenClaims, RefreshToken};
use crate::AppState;

use super::{
    create_token_pair,
    errors::{ServiceError, ServiceResult},
    revoke_access_token,
};

pub async fn refresh_tokens(
    state: AppState,
    claims: AccessTokenClaims,
    refresh_token: &str,
) -> ServiceResult<(AccessToken, RefreshToken)> {
    let AppState {
        pg_pool,
        redis_pool,
        settings,
    } = &state;

    let mut tx = pg_pool.begin().await?;

    let (device_id, jti) = refresh_tokens::delete_by_token(&mut *tx, refresh_token)
        .await?
        .ok_or(ServiceError::InvalidRefreshToken)?;

    if jti != claims.jti {
        return Err(ServiceError::TokenMismatch);
    }

    let device = devices::fetch_by_id(&mut *tx, redis_pool, device_id)
        .await?
        .ok_or(ServiceError::DeviceNotFound(device_id))?;

    let new_tokens = create_token_pair(&mut *tx, device, &settings.jwt).await?;

    revoke_access_token(redis_pool, claims, &settings.jwt).await?;

    tx.commit().await?;

    Ok(new_tokens)
}
