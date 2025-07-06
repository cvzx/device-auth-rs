use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use deadpool_redis::redis::RedisError;
use serde::Serialize;

use crate::{db::DatabaseError, services::errors::ServiceError};

pub type AppResult<T> = Result<T, AppError>;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("Refresh token is invalid")]
    RefreshTokenInvalid,

    #[error("Refresh token is missing")]
    MissingRefreshToken,

    #[error("Device not found")]
    DeviceNotFound,

    #[error("Encoding token failed")]
    TokenEncodingError(#[from] jsonwebtoken::errors::Error),

    #[error("Database error: {0}")]
    DatabaseError(#[from] DatabaseError),

    #[error("Database error: {0}")]
    SqlxError(#[from] sqlx::Error),

    #[error("Database redis pool error: {0}")]
    RedisPoolError(#[from] deadpool_redis::PoolError),

    #[error("Database redis error: {0}")]
    RedisError(#[from] RedisError),

    #[error("Service error: {0}")]
    ServiceError(#[from] ServiceError),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        #[derive(Serialize)]
        struct ErrorResponse {
            message: String,
        }

        let (status, message) = match self {
            AppError::RefreshTokenInvalid => (StatusCode::UNAUTHORIZED, self.to_string()),
            AppError::MissingRefreshToken => (StatusCode::BAD_REQUEST, self.to_string()),

            AppError::ServiceError(ServiceError::AuthenticationError) => (
                StatusCode::UNAUTHORIZED,
                "Authentication failed".to_string(),
            ),
            AppError::ServiceError(ServiceError::InvalidToken(_)) => {
                (StatusCode::UNAUTHORIZED, "Invalid token".to_string())
            }
            _ => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal server error".to_owned(),
            ),
        };

        (status, Json(ErrorResponse { message })).into_response()
    }
}
