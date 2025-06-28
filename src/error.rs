#[derive(Debug, thiserror::Error)]
//TODO: need good error messages
pub enum AppError {
    #[error("Refresh token is missing")]
    MissingRefreshToken,
    #[error("Authorization token is invalid")]
    AuthTokenInvalid,
    #[error("Authorization token is missing")]
    AuthTokenMissing,
    // TODO: need to add context/source
    #[error("Encoding authorization error failed")]
    AuthTokenEncodingError,
}

pub type AppResult<T> = Result<T, AppError>;
