pub mod blacklisted_tokens_repo;
pub mod connection;
pub mod devices_repo;
pub mod refresh_tokens_repo;

pub type DatabaseResult<T> = Result<T, sqlx::Error>;
