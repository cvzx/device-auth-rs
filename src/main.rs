use std::{net::SocketAddr, sync::Arc};
use tokio::signal;

use device_auth::{app, config::Settings, db, AppState};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(debug_assertions)]
    dotenv::dotenv().ok();

    let settings = Settings::new()?;
    let addr = format!("{}:{}", &settings.server.host, settings.server.port);
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();

    let state = AppState {
        pg_pool: db::connection::create_pg_pool(&settings.database).await?,
        redis_pool: db::connection::create_redis_pool(&settings.redis).await?,
        settings: Arc::new(settings),
    };

    let app = app(state).await;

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
