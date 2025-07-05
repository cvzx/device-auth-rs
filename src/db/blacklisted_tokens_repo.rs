use super::DatabaseResult;
use chrono::{DateTime, Utc};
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
        -- Can be simplified to * if we change timestamp columns to timestampz
        SELECT
            id,
            jti,
            device_id,
            exp             AT TIME ZONE 'UTC' as "exp!: DateTime<Utc>",
            effective_at    AT TIME ZONE 'UTC' as "effective_at!: DateTime<Utc>",
            created_at      AT TIME ZONE 'UTC' as "created_at!: DateTime<Utc>",
            updated_at      AT TIME ZONE 'UTC' as "updated_at!: DateTime<Utc>"
        FROM blacklisted_tokens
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
    let exp = DateTime::from_timestamp(token.exp as i64, 0)
        .expect("Generated timestamp should always be valid")
        .naive_utc();
    let effective_at = token.effective_at.naive_utc();

    // Can be simplified if we change timestamp columns to timestampz
    let token = sqlx::query_as!(
        BlacklistedToken,
        r#"
        INSERT INTO blacklisted_tokens (
            jti,
            device_id,
            exp,
            effective_at,
            created_at,
            updated_at
        )
        VALUES ($1, $2, $3, $4, NOW(), NOW())
        ON CONFLICT (jti) DO NOTHING
        RETURNING
            -- Can be simplified to * if we change timestamp columns to timestampz
            id,
            jti,
            device_id,
            exp             AT TIME ZONE 'UTC' as "exp!: DateTime<Utc>",
            effective_at    AT TIME ZONE 'UTC' as "effective_at!: DateTime<Utc>",
            created_at      AT TIME ZONE 'UTC' as "created_at!: DateTime<Utc>",
            updated_at      AT TIME ZONE 'UTC' as "updated_at!: DateTime<Utc>"
        "#,
        token.jti,
        token.device_id,
        exp,
        effective_at
    )
    .fetch_one(conn)
    .await?;

    Ok(token)
}
