use deadpool_redis::redis::AsyncCommands;

use crate::models::AccessTokenClaims;

use super::errors::ServiceResult;

pub async fn revoke_access_token(
    conn: deadpool_redis::Pool,
    claims: &AccessTokenClaims,
) -> ServiceResult<()> {
    let mut conn = conn.get().await?;

    let key = format!("blacklist:jti:{}", &claims.jti);
    let exp = claims.exp;

    let _: () = conn.set_ex(key, &claims.jti, exp).await?;

    Ok(())
}
