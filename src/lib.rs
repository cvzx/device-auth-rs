use axum::Router;
use axum_client_ip::ClientIpSource;
use routes::{api_routes, private_routes};
use sqlx::PgPool;
use tower_http::trace::{DefaultMakeSpan, DefaultOnFailure, DefaultOnResponse, TraceLayer};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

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
    //init_tracing();

    Router::new()
        .nest("/v1", api_routes())
        .nest("/_private", private_routes())
        .layer(ClientIpSource::RightmostXForwardedFor.into_extension())
        .layer(ClientIpSource::ConnectInfo.into_extension())
        //.layer(
        //    TraceLayer::new_for_http()
        //        //for load testing
        //        //.on_failure(DefaultOnFailure::new().level(tracing::Level::ERROR)),
        //    //.make_span_with(DefaultMakeSpan::new().level(tracing::Level::INFO))
        //    //.on_response(DefaultOnResponse::new().level(tracing::Level::INFO))
        //    //.on_failure(DefaultOnFailure::new().level(tracing::Level::ERROR)),
        //)
        .with_state(app_state)
}

fn init_tracing() {
    if std::env::var("DISABLE_TRACING").is_ok() || std::env::var("TEST").is_ok() {
        return;
    }
    static INIT: std::sync::Once = std::sync::Once::new();

    INIT.call_once(|| {
        tracing_subscriber::registry()
            .with(
                tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| {
                    format!(
                        //for load testing
                        "{}=info,tower_http=error,sqlx=error",
                        //"{}=info,tower_http=info,sqlx=warn",
                        env!("CARGO_CRATE_NAME")
                    )
                    .into()
                }),
            )
            .with(tracing_subscriber::fmt::layer().compact())
            .init();
    })
}
