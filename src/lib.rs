use axum::Router;
use axum_client_ip::ClientIpSource;
use routes::{api_routes, private_routes};
use sqlx::PgPool;

pub mod db;
pub mod errors;
pub mod models;
pub mod services;

mod handlers;
mod routes;
mod utils;

#[derive(Debug, Clone)]
pub struct AppState {
    pub pg_pool: PgPool,
    pub redis_pool: deadpool_redis::Pool,
}

pub async fn app(app_state: AppState) -> Router {
    Router::new()
        .nest("/v1", api_routes())
        .nest("/_private", private_routes())
        .layer(ClientIpSource::RightmostXForwardedFor.into_extension())
        .layer(ClientIpSource::ConnectInfo.into_extension())
        .with_state(app_state)
}
