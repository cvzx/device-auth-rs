use axum::{
    http::StatusCode,
    routing::{delete, get, post},
    Router,
};
use sqlx::PgPool;

use crate::handlers;

pub fn api_routes() -> Router<PgPool> {
    Router::new()
        .route("/check_in", post(handlers::check_in_handler))
        .route("/device", get(handlers::device_handler))
        .route(
            "/refresh_token",
            post(handlers::refresh_token_post_handler).get(handlers::refresh_token_get_handler),
        )
        .route("/logout", delete(handlers::logout_handler))
        // TODO: Check if authentication needed for this enpdoint
        .route("/ping", get(|| async { StatusCode::OK }))
}

pub fn private_routes() -> Router<PgPool> {
    Router::new().route("/ping", get(|| async { StatusCode::OK }))
}
