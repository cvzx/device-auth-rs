use deadpool_redis::redis::AsyncCommands;
use deadpool_redis::Pool;

use crate::models::AccessTokenClaims;

use super::DatabaseResult;

pub async fn is_token_blacklisted(conn: &Pool, jti: &str) -> DatabaseResult<bool> {
    let mut conn = conn.get().await?;

    let key = format!("blacklist:jti:{}", jti);
    let exist = conn.exists(key).await?;

    Ok(exist)
}

pub async fn blacklist_token(conn: &Pool, claims: AccessTokenClaims) -> DatabaseResult<()> {
    let mut conn = conn.get().await?;

    let key = format!("blacklist:jti:{}", &claims.jti);
    let exp = claims.exp;

    let _: () = conn.set_ex(key, &claims.jti, exp).await?;

    Ok(())
}
