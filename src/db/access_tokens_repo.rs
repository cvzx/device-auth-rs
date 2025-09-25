use deadpool_redis::redis::AsyncCommands;

use crate::config::JwtConfig;
use crate::models::AccessTokenClaims;

use super::DatabaseResult;

pub async fn is_token_blacklisted(conn: &deadpool_redis::Pool, jti: &str) -> DatabaseResult<bool> {
    let mut conn = conn.get().await?;

    let key = format!("blacklist:jti:{jti}");
    if let Some(effective_at) = conn.get::<_, Option<i64>>(&key).await? {
        let now = chrono::Utc::now().timestamp();

        return Ok(now >= effective_at);
    }

    Ok(false)
}

pub async fn blacklist_token(
    conn: &deadpool_redis::Pool,
    claims: AccessTokenClaims,
    jwt_config: &JwtConfig,
) -> DatabaseResult<()> {
    let now = chrono::Utc::now().timestamp();

    if claims.exp <= now as u64 {
        return Ok(());
    }

    let mut conn = conn.get().await?;

    let key = format!("blacklist:jti:{}", &claims.jti);
    let effective_at = now + jwt_config.blacklisted_token_graceful as i64;
    let ttl = claims.exp - now as u64;

    let _: () = conn.set_ex(key, effective_at, ttl).await?;

    Ok(())
}
