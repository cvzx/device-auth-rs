pub mod access_tokens_repo;
pub mod connection;
pub mod devices_cached_repo;
pub mod devices_repo;
pub mod refresh_tokens_repo;

pub type DatabaseResult<T> = Result<T, DatabaseError>;

#[derive(Debug, thiserror::Error)]
pub enum DatabaseError {
    #[error("{0}")]
    Sqlx(#[from] sqlx::Error),

    #[error("Failed build redis pool")]
    RedisCreatePoolError(#[from] deadpool_redis::CreatePoolError),

    #[error("Redis pool error: {0}")]
    RedisPoolError(#[from] deadpool_redis::PoolError),

    #[error("Redis error: {0}")]
    RedisError(#[from] deadpool_redis::redis::RedisError),

    #[error("Encoding to bincode failed")]
    BincodeEncodingError(#[from] bincode::error::EncodeError),

    #[error("Decoding from bincode failed")]
    BincodeDecodingError(#[from] bincode::error::DecodeError),
}
