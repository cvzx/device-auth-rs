pub mod connection;
pub mod devices_repo;
pub mod refresh_tokens_repo;

#[derive(thiserror::Error, std::fmt::Debug)]
pub enum DatabaseError {
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),
}

pub type DatabaseResult<T> = Result<T, DatabaseError>;
