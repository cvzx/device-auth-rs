pub mod blacklisted_tokens_repo;
pub mod connection;
pub mod devices_repo;
pub mod refresh_tokens_repo;

pub type DatabaseResult<T> = Result<T, DatabaseError>;

#[derive(Debug, thiserror::Error)]
pub enum DatabaseError {
    #[error("{0}")]
    Sqlx(#[from] sqlx::Error),
    #[error("{0}")]
    DeadpoolRedis(#[from] deadpool_redis::CreatePoolError),
}
