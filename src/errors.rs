use crate::db::DatabaseError;

#[derive(Debug, thiserror::Error)]
//TODO: need good error messages
pub enum AppError {
    #[error("Refresh token is missing")]
    MissingRefreshToken,
    #[error("Access token is invalid")]
    AccessTokenInvalid,
    #[error("Access token is missing")]
    AccessTokenMissing,
    // TODO: need to add context/source
    #[error("Encoding Access Token failed")]
    TokenEncodingError,
    #[error("{0}")]
    DatabaseError(#[from] DatabaseError),
    #[error("Database error: {0}")]
    SqlxError(#[from] sqlx::Error),
}

pub type AppResult<T> = Result<T, AppError>;
