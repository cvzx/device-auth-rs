use std::net::SocketAddr;

use axum::Router;
use axum_client_ip::ClientIpSource;
use routes::{api_routes, private_routes};
mod db;
mod errors;
mod handlers;
mod models;
mod routes;
mod services;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenv::dotenv().ok();

    let conn = db::connection::create_pool().await?;

    let app = Router::new()
        .nest("/v1", api_routes())
        .nest("/_private", private_routes())
        .layer(ClientIpSource::RightmostXForwardedFor.into_extension())
        // TODO: Current clients in prod do not forward read client IP
        .layer(ClientIpSource::ConnectInfo.into_extension())
        .with_state(conn);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();

    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await
    .unwrap();
    Ok(())
}
