use sqlx::PgPool;

use crate::{
    db::{devices_repo as devices, refresh_tokens_repo as refresh_tokens},
    models::{AccessToken, RefreshToken},
};

use super::{
    authenticate::authenticate,
    errors::{ServiceError, ServiceResult},
    revoke, tokens,
};

pub async fn refresh_tokens(
    pg_conn: PgPool,
    redis_conn: deadpool_redis::Pool,
    access_token: &str,
    refresh_token: &str,
) -> ServiceResult<(AccessToken, RefreshToken)> {
    let mut tx = pg_conn.begin().await?;

    let (device_id, jti) = refresh_tokens::delete_by_token(&mut *tx, refresh_token)
        .await?
        .ok_or(ServiceError::InvalidRefreshToken)?;

    // Unsafe check access_token, signature not verified
    // this is not safe, but this how it was implemented in original code
    let claims = authenticate(redis_conn.clone(), access_token, false).await?;

    if jti != claims.jti {
        return Err(ServiceError::TokenMismatch);
    }

    let device = devices::find_by_id(&mut *tx, device_id)
        .await?
        .ok_or(ServiceError::DeviceNotFound(device_id))?;

    let new_tokens = tokens::build_token_pair(&mut *tx, device).await?;

    revoke::revoke_access_token(redis_conn, &claims).await?;

    tx.commit().await?;

    Ok(new_tokens)
}
