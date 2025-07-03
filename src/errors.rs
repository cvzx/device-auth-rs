use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::Serialize;

pub type AppResult<T> = Result<T, AppError>;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("Access token is invalid")]
    AccessTokenInvalid,
    #[error("Refresh token is invalid")]
    RefreshTokenInvalid,
    #[error("Access token is missing")]
    AccessTokenMissing,
    #[error("Refresh token is missing")]
    MissingRefreshToken,
    #[error("Device not found")]
    DeviceNotFound,
    #[error("Encoding token failed")]
    TokenEncodingError(#[from] jsonwebtoken::errors::Error),
    #[error("Database error: {0}")]
    DatabaseError(#[from] sqlx::Error),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        #[derive(Serialize)]
        struct ErrorResponse {
            message: String,
        }

        let (status, message) = match self {
            AppError::AccessTokenInvalid => (StatusCode::UNAUTHORIZED, self.to_string()),
            AppError::RefreshTokenInvalid => (StatusCode::UNAUTHORIZED, self.to_string()),
            AppError::AccessTokenMissing => (StatusCode::UNAUTHORIZED, self.to_string()),
            AppError::MissingRefreshToken => (StatusCode::BAD_REQUEST, self.to_string()),
            _ => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal server error".to_owned(),
            ),
        };

        (status, Json(ErrorResponse { message })).into_response()
    }
}
