use super::DatabaseResult;
use sqlx::{Acquire, Postgres};

// TODO: reimport to short path
use crate::models::refresh_token::{NewRefreshToken, RefreshToken};

pub async fn insert_refresh_token<'a, A>(
    conn: A,
    token: NewRefreshToken,
) -> DatabaseResult<RefreshToken>
where
    A: Acquire<'a, Database = Postgres>,
{
    let mut conn = conn.acquire().await?;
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
    .fetch_one(&mut *conn)
    .await?;

    Ok(refresh_token)
}
