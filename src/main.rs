use std::net::SocketAddr;

use axum_client_ip::ClientIpSource;
use routes::api_routes;
mod db;
mod errors;
mod handlers;
mod models;
mod routes;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenv::dotenv().ok();

    let conn = db::connection::create_pool().await?;
    let app = api_routes()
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
