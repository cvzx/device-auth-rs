use deadpool_redis::redis::RedisError;

use crate::db::DatabaseError;

pub type ServiceResult<T> = Result<T, ServiceError>;

#[derive(Debug, thiserror::Error)]
pub enum ServiceError {
    #[error("Database error: {0}")]
    DatabaseError(#[from] DatabaseError),

    #[error("Database error: {0}")]
    SqlxError(#[from] sqlx::Error),

    #[error("Database redis pool error: {0}")]
    RedisPoolError(#[from] deadpool_redis::PoolError),

    #[error("Database redis error: {0}")]
    RedisError(#[from] RedisError),

    #[error("Authentication failed")]
    AuthenticationError,

    #[error("Token is invalid: {0}")]
    InvalidToken(#[from] jsonwebtoken::errors::Error),

    #[error("Refresh token is invalid")]
    InvalidRefreshToken,

    #[error("Refresh Token doesn't match Access Token")]
    TokenMismatch,

    #[error("Device with id: {0} not found")]
    DeviceNotFound(i64),
    //#[error("Encoding to bincode failed")]
    //BincodeEncodingError(#[from] bincode::error::EncodeError),
    //
    //#[error("Decoding from bincode failed")]
    //BincodeDecodingError(#[from] bincode::error::DecodeError),
}
