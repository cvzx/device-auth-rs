use atenea_rs::models::AccessToken;
use axum::body::Body;
use axum::http::Response;
use axum::Router;
use deadpool_redis::{Config, Runtime};
use serde::de::DeserializeOwned;
use sqlx::PgPool;
use std::env;

use atenea_rs::{app, AppState};
use atenea_rs::{db::devices_repo, services::tokens};

pub async fn create_test_app(pg_pool: PgPool) -> (Router, AppState) {
    let app_state = test_app_state(pg_pool);

    (app(app_state.clone()).await, app_state)
}

pub fn test_app_state(pg_pool: PgPool) -> AppState {
    let redis_url = env::var("REDIS_URL").expect("REDIS_URL must be set");
    let redis_pool = Config::from_url(redis_url)
        .create_pool(Some(Runtime::Tokio1))
        .unwrap();

    AppState {
        pg_pool,
        redis_pool,
    }
}

pub async fn create_test_auth_header(conn: &PgPool, device_uuid: &str) -> String {
    let access_token = create_test_access_token(conn, device_uuid).await;

    format!("Bearer {}", access_token.token)
}

pub async fn create_test_access_token(conn: &PgPool, device_uuid: &str) -> AccessToken {
    let mut conn = conn.acquire().await.expect("Failed to acquire connection");

    let device = devices_repo::find_by_device_uuid(&mut *conn, device_uuid)
        .await
        .expect("Error fetching test device by uuid")
        .expect("Couldn't find test device");

    let (access_token, _) = tokens::build_token_pair(&mut *conn, device)
        .await
        .expect("Error generating test access token");

    access_token
}

pub async fn deser_body<T: DeserializeOwned>(response: Response<Body>) -> T {
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("Failed to read response body");

    serde_json::from_slice(&body_bytes).expect(&format!(
        "Failed to deserialize response as {}",
        std::any::type_name::<T>()
    ))
}
