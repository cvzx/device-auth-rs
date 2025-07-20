//use deadpool_redis::redis::AsyncCommands;
//use jsonwebtoken::{Algorithm, DecodingKey, Validation};
//
//use crate::{
//    handlers::{ISSUER, SECRET},
//    models::access_token::AccessTokenClaims,
//};
//
//use super::errors::{ServiceError, ServiceResult};
//
//pub async fn authenticate(
//    conn: deadpool_redis::Pool,
//    access_token: &str,
//    verify: bool,
//) -> ServiceResult<AccessTokenClaims> {
//    let claims = if verify {
//        decode(&access_token)?
//    } else {
//        decode_insecure(&access_token)?
//    };
//
//    if is_in_blacklist(conn, &claims.jti).await? {
//        return Err(ServiceError::AuthenticationError);
//    }
//
//    Ok(claims)
//}
//
//fn decode(token: &str) -> ServiceResult<AccessTokenClaims> {
//    let mut validation = Validation::new(Algorithm::HS256);
//    validation.set_issuer(&[ISSUER]);
//
//    let key = DecodingKey::from_secret(SECRET);
//    let claims = jsonwebtoken::decode(token, &key, &validation)?.claims;
//
//    Ok(claims)
//}
//
//fn decode_insecure(token: &str) -> ServiceResult<AccessTokenClaims> {
//    let mut validation = Validation::new(Algorithm::HS256);
//    validation.insecure_disable_signature_validation();
//    validation.validate_exp = false;
//    validation.validate_nbf = false;
//
//    let key = DecodingKey::from_secret(SECRET);
//    let claims = jsonwebtoken::decode(token, &key, &validation)?.claims;
//
//    Ok(claims)
//}
//
//async fn is_in_blacklist(conn: deadpool_redis::Pool, jti: &str) -> ServiceResult<bool> {
//    let mut conn = conn.get().await?;
//
//    let key = format!("blacklist:jti:{}", jti);
//    let exists: bool = conn.exists(key).await?;
//
//    Ok(exists)
//}
