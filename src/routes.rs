use axum::{routing::get, Router};

use crate::handlers;

pub fn api_routes() -> Router {
    Router::new()
        .route("/refresh_token", get(handlers::refresh_token_handler))
        .route("/create_token", get(handlers::create_token_handler))
}
