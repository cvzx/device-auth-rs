use std::{net::SocketAddr, time::Duration};

use axum::{extract::Request, http::Response, Router};
use axum_client_ip::ClientIpSource;
use routes::{api_routes, private_routes};
use sqlx::PgPool;
use tokio::signal;
use tower_http::trace::TraceLayer;
use tracing::Span;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod db;
mod errors;
mod handlers;
mod models;
mod routes;
mod services;
mod utils;

#[derive(Debug, Clone)]
struct AppState {
    pub pg_pool: PgPool,
    pub redis_pool: deadpool_redis::Pool,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenv::dotenv().ok();

    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| format!("{}=debug", env!("CARGO_CRATE_NAME")).into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let pg_pool = db::connection::create_pg_pool().await?;
    let redis_pool = db::connection::create_redis_pool().await?;

    let app_state = AppState {
        pg_pool,
        redis_pool,
    };

    let app = Router::new()
        .nest("/v1", api_routes())
        .nest("/_private", private_routes())
        .layer(ClientIpSource::RightmostXForwardedFor.into_extension())
        .layer(ClientIpSource::ConnectInfo.into_extension())
        //.layer(
        //    TraceLayer::new_for_http()
        //        .on_request(|_request: &Request<_>, _span: &Span| {})
        //        .on_response(|_response: &Response<_>, _latency: Duration, _span: &Span| {})
        //        .on_failure(|_error, latency: Duration, _span: &Span| {
        //            tracing::error!(latency = ?latency, "HTTP request failed");
        //        }),
        //)
        .with_state(app_state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();

    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal())
    .await
    .unwrap();
    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("Failed to install SIGINT handler");
    };

    let sigterm = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("Failed to install SIGTERM handler")
            .recv()
            .await;
    };

    tokio::select! {
        _ = ctrl_c => {},
        _ = sigterm => {},
    }
}
