use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use deadpool_redis::redis::RedisError;
use serde::Serialize;

use crate::{db::DatabaseError, services::errors::ServiceError};

// TODO: move to extractors/authentication?
#[derive(Debug, thiserror::Error)]
pub enum AuthError {
    #[error("Access token is missing")]
    MissingAccessToken,

    #[error("Access token is invalid")]
    InvalidToken,

    #[error("Access token is blacklisted")]
    TokenBlacklisted,

    #[error("Database error: {0}")]
    DatabaseError(#[from] DatabaseError),
}

impl IntoResponse for AuthError {
    fn into_response(self) -> Response {
        #[derive(Serialize)]
        struct ErrorResponse {
            message: &'static str,
        }

        let (status, message) = match self {
            AuthError::MissingAccessToken => (StatusCode::UNAUTHORIZED, "Authentication required"),
            AuthError::InvalidToken => (StatusCode::UNAUTHORIZED, "Invalid authentication"),
            AuthError::TokenBlacklisted => (StatusCode::UNAUTHORIZED, "Invalid authentication1"),
            _ => (StatusCode::INTERNAL_SERVER_ERROR, "Internal server error"),
        };

        (status, Json(ErrorResponse { message })).into_response()
    }
}

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("Access token is missing")]
    MissingAccessToken,

    #[error("Refresh token is missing")]
    MissingRefreshToken,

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
            AppError::MissingRefreshToken => (StatusCode::UNAUTHORIZED, self.to_string()),

            AppError::MissingAccessToken => (StatusCode::UNAUTHORIZED, self.to_string()),

            AppError::ServiceError(ServiceError::AuthenticationError) => {
                (StatusCode::UNAUTHORIZED, self.to_string())
            }

            AppError::ServiceError(ServiceError::InvalidToken(_)) => {
                (StatusCode::UNAUTHORIZED, self.to_string())
            }

            AppError::ServiceError(ServiceError::InvalidRefreshToken) => {
                (StatusCode::UNAUTHORIZED, self.to_string())
            }

            _ => (
                StatusCode::INTERNAL_SERVER_ERROR,
                self.to_string(), //"Internal server error2".to_owned(),
            ),
        };

        (status, Json(ErrorResponse { message })).into_response()
    }
}
