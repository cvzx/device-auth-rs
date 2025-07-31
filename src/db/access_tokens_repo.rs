use chrono::{DateTime, Utc};
use sqlx::PgExecutor;

use crate::models::{BlacklistedToken, NewBlacklistedToken};

use super::DatabaseResult;

//pub async fn is_token_blacklisted(conn: &Pool, jti: &str) -> DatabaseResult<bool> {
//    let mut conn = conn.get().await?;
//
//    let key = format!("blacklist:jti:{}", jti);
//    let exist = conn.exists(key).await?;
//
//    Ok(exist)
//}
//
//pub async fn blacklist_token(conn: &Pool, claims: AccessTokenClaims) -> DatabaseResult<()> {
//    let mut conn = conn.get().await?;
//
//    let key = format!("blacklist:jti:{}", &claims.jti);
//    let exp = claims.exp;
//
//    let _: () = conn.set_ex(key, &claims.jti, exp).await?;
//
//    Ok(())
//}

pub async fn is_token_blacklisted(conn: impl PgExecutor<'_>, jti: &str) -> DatabaseResult<bool> {
    let row = sqlx::query!(
        r#"
        SELECT EXISTS ( SELECT 1 FROM blacklisted_tokens WHERE jti = $1 AND effective_at <= NOW())
        "#,
        jti,
    )
    .fetch_one(conn)
    .await?;

    Ok(row.exists.unwrap())
}

pub async fn blacklist_token(
    conn: impl PgExecutor<'_>,
    token: NewBlacklistedToken,
) -> DatabaseResult<BlacklistedToken> {
    let exp = DateTime::from_timestamp(token.exp as i64, 0)
        .expect("Generated timestamp should always be valid")
        .naive_utc();
    let effective_at = token.effective_at.naive_utc();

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
        token.device_id.0,
        exp,
        effective_at
    )
    .fetch_one(conn)
    .await?;

    Ok(token)
}
