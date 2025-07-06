use deadpool_redis::redis::RedisError;

use crate::db::DatabaseError;

pub type ServiceResult<T> = Result<T, ServiceError>;

#[derive(Debug, thiserror::Error)]
pub enum ServiceError {
    #[error("Database error: {0}")]
    DatabaseError(#[from] DatabaseError),

    #[error("Authentication failed")]
    AuthenticationError,

    #[error("Database redis pool error: {0}")]
    RedisPoolError(#[from] deadpool_redis::PoolError),

    #[error("Token is invalid: {0}")]
    InvalidToken(#[from] jsonwebtoken::errors::Error),

    #[error("Database redis error: {0}")]
    RedisError(#[from] RedisError),
}
