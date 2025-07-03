use super::DatabaseResult;
use chrono::DateTime;
use sqlx::PgExecutor;

// TODO: reimport to short path
use crate::models::blacklisted_token::{BlacklistedToken, NewBlacklistedToken};

pub async fn find_effective_by_jti(
    conn: impl PgExecutor<'_>,
    jti: &str,
) -> DatabaseResult<Option<BlacklistedToken>> {
    let token = sqlx::query_as!(
        BlacklistedToken,
        r#"
        SELECT * FROM blacklisted_tokens
        WHERE jti = $1 AND effective_at <= NOW()
        "#,
        jti,
    )
    .fetch_optional(conn)
    .await?;

    Ok(token)
}

pub async fn insert(
    conn: impl PgExecutor<'_>,
    token: NewBlacklistedToken,
) -> DatabaseResult<BlacklistedToken> {
    let exp = DateTime::from_timestamp(token.exp as i64, 0);

    let token = sqlx::query_as!(
        BlacklistedToken,
        r#"
        INSERT INTO blacklisted_tokens (
            jti,
            device_id,
            exp,
            effective_at
        )
        VALUES ($1, $2, $3, NOW())
        RETURNING *;
        "#,
        token.jti,
        token.device_id,
        exp,
    )
    .fetch_one(conn)
    .await?;

    Ok(token)
}
