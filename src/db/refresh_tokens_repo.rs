use super::DatabaseResult;
use sqlx::PgExecutor;

// TODO: reimport to short path
use crate::models::refresh_token::{NewRefreshToken, RefreshToken};

pub async fn insert_refresh_token(
    conn: impl PgExecutor<'_>,
    token: NewRefreshToken,
) -> DatabaseResult<RefreshToken> {
    let refresh_token = sqlx::query_as!(
        RefreshToken,
        r#"
        INSERT INTO refresh_tokens (
            token,
            jti,
            exp,
            device_id
        )
        VALUES ($1, $2, $3, $4)
        RETURNING *;
        "#,
        token.token,
        token.jti,
        token.exp,
        token.device_id,
    )
    .fetch_one(conn)
    .await?;

    Ok(refresh_token)
}
