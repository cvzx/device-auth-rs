use axum::{
    http::StatusCode,
    routing::{delete, get, post},
    Router,
};

use crate::{handlers, AppState};

pub fn api_routes() -> Router<AppState> {
    Router::new()
        .route("/check_in", post(handlers::check_in_handler))
        .route("/device", get(handlers::device_handler))
        .route(
            "/refresh_token",
            post(handlers::refresh_token_post_handler).get(handlers::refresh_token_get_handler),
        )
        .route("/logout", delete(handlers::logout_handler))
        .route("/ping", get(handlers::ping_handler))
}

pub fn private_routes() -> Router<AppState> {
    Router::new().route("/ping", get(|| async { StatusCode::OK }))
}
