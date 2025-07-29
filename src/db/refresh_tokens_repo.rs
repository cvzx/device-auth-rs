use super::DatabaseResult;
use chrono::{DateTime, Utc};
use sqlx::PgExecutor;

// TODO: reimport to short path
use crate::models::{
    device::DeviceId,
    refresh_token::{NewRefreshToken, RefreshToken},
};

pub async fn insert(
    conn: impl PgExecutor<'_>,
    token: NewRefreshToken,
) -> DatabaseResult<RefreshToken> {
    let exp = DateTime::from_timestamp(token.exp as i64, 0)
        .expect("Generated timestamp should always be valid")
        .naive_utc();

    let refresh_token = sqlx::query_as!(
        RefreshToken,
        r#"
        INSERT INTO refresh_tokens (
            token,
            jti,
            exp,
            device_id,
            created_at,
            updated_at
        )
        VALUES ($1, $2, $3, $4, NOW(), NOW())
        RETURNING
            -- Can be simplified to * if we change timestamp columns to timestampz
            id,
            token,
            jti,
            device_id,
            exp             AT TIME ZONE 'UTC' as "exp!: DateTime<Utc>",
            created_at      AT TIME ZONE 'UTC' as "created_at!: DateTime<Utc>",
            updated_at      AT TIME ZONE 'UTC' as "updated_at!: DateTime<Utc>"
        "#,
        token.token,
        token.jti,
        exp,
        token.device_id.0,
    )
    .fetch_one(conn)
    .await?;

    Ok(refresh_token)
}

pub async fn delete_by_token(
    conn: impl PgExecutor<'_>,
    token: &str,
) -> DatabaseResult<Option<(DeviceId, String)>> {
    let result = sqlx::query!(
        r#"
        DELETE FROM refresh_tokens
        WHERE token = $1
        RETURNING
            device_id,
            jti
        "#,
        token,
    )
    .fetch_optional(conn)
    .await?;

    Ok(result.map(|row| (DeviceId(row.device_id), row.jti)))
}

pub async fn delete_by_device(
    conn: impl PgExecutor<'_>,
    device_id: DeviceId,
) -> DatabaseResult<()> {
    sqlx::query!(
        r#"
        DELETE FROM refresh_tokens WHERE device_id = $1
        "#,
        device_id.0,
    )
    .execute(conn)
    .await?;

    Ok(())
}
