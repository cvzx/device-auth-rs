use axum::{
    Router,
    body::Body,
    http::{Request, Response},
};
use chrono::{DateTime, Utc};
use serde::de::DeserializeOwned;
use sqlx::PgPool;
use std::sync::Arc;
use tower::ServiceExt;

use atenea_rs::config::{JwtConfig, Settings};
use atenea_rs::models::{AccessToken, AccessTokenClaims, Device, RefreshRequest, RefreshToken};
use atenea_rs::{AppState, db, services};

#[derive(Debug)]
pub struct TestApp {
    pub router: Router,
    pub state: AppState,
}

#[derive(Debug)]
pub struct TestAppBuilder {
    settings: Settings,
}

impl TestAppBuilder {
    pub fn new() -> Self {
        let settings = Settings::with_mode("test").expect("Failed to load test config");

        Self { settings }
    }

    pub fn with_jwt_expiration(mut self, verify: bool) -> Self {
        self.settings.jwt.verify_expiration = verify;

        self
    }

    pub fn with_jwt_blacklisted_token_graceful(mut self, period: u64) -> Self {
        self.settings.jwt.blacklisted_token_graceful = period;

        self
    }

    pub async fn build(self, pg_pool: PgPool) -> TestApp {
        let redis_pool = db::connection::create_redis_pool(&self.settings.redis)
            .await
            .expect("Failed to create test redis connection");
        let state = AppState {
            pg_pool,
            redis_pool,
            settings: Arc::new(self.settings),
        };
        let router = atenea_rs::app(state.clone()).await;

        TestApp { router, state }
    }
}

//pub async fn create_test_app(pg_pool: PgPool) -> (Router, AppState) {
//    let settings = Settings::with_mode("test").expect("Failed to load test config");
//
//    let state = AppState {
//        pg_pool,
//        redis_pool: db::connection::create_redis_pool(&settings.redis)
//            .await
//            .expect("Failed to create test redis connection"),
//        settings: Arc::new(settings),
//    };
//
//    (app(state.clone()).await, state)
//}

//pub async fn create_test_app_with_jwt_config(
//    pg_pool: PgPool,
//    jwt_config: JwtConfig,
//) -> (Router, AppState) {
//    let settings = Settings::new();
//
//    let redis_url = env::var("REDIS_URL").expect("REDIS_URL must be set");
//    let redis_pool = Config::from_url(redis_url)
//        .create_pool(Some(Runtime::Tokio1))
//        .unwrap();
//
//    let app_state = AppState {
//        pg_pool,
//        redis_pool,
//        settings: Arc::new(jwt_config),
//    };
//
//    (app(app_state.clone()).await, app_state)
//}

pub async fn create_test_auth_header(state: AppState, device_uuid: &str) -> String {
    let (AccessToken { token, .. }, _) = create_test_token_pair(state, device_uuid).await;

    format!("Bearer {token}")
}

pub async fn create_test_token_pair(
    state: AppState,
    device_uuid: &str,
) -> (AccessToken, RefreshToken) {
    let AppState {
        pg_pool,
        redis_pool: _,
        settings,
    } = &state;

    let mut conn = pg_pool
        .acquire()
        .await
        .expect("Failed to acquire connection");

    let device = db::devices_repo::find_by_device_uuid(&mut *conn, device_uuid)
        .await
        .expect("Error fetching test device by uuid")
        .expect("Couldn't find test device");

    services::create_token_pair(&mut *conn, device, &settings.jwt)
        .await
        .expect("Error generating test access token")
}

pub async fn deser_body<T: DeserializeOwned>(response: Response<Body>) -> T {
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("Failed to read response body");

    serde_json::from_slice(&body_bytes).unwrap_or_else(|_| {
        panic!(
            "Failed to deserialize response as {}",
            std::any::type_name::<T>()
        )
    })
}

pub async fn body_string(response: Response<Body>) -> String {
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("Failed to read response body");

    String::from_utf8_lossy(&body_bytes).to_string()
}

pub async fn make_device_request(router: Router, auth_header: &str) -> Response<Body> {
    router
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/v1/device")
                .header("content-type", "application/json")
                .header("x-forwarded-for", "127.0.0.1")
                .header("Authorization", auth_header)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap()
}

pub async fn make_logout_request(router: Router, auth_header: &str) -> Response<Body> {
    router
        .oneshot(
            Request::builder()
                .method("DELETE")
                .uri("/v1/logout")
                .header("content-type", "application/json")
                .header("x-forwarded-for", "127.0.0.1")
                .header("Authorization", auth_header)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap()
}

pub async fn make_public_ping_request(router: Router, auth_header: &str) -> Response<Body> {
    router
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/v1/ping")
                .header("content-type", "application/json")
                .header("x-forwarded-for", "127.0.0.1")
                .header("Authorization", auth_header)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap()
}

pub async fn make_post_refresh_tokens_request(
    router: Router,
    auth_header: &str,
    refresh_token: String,
) -> Response<Body> {
    let body_params = RefreshRequest { refresh_token };
    let json_body_params = serde_json::to_string(&body_params).unwrap();

    router
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/v1/refresh_token")
                .header("content-type", "application/json")
                .header("x-forwarded-for", "8.8.8.8")
                .header("Authorization", auth_header)
                .body(Body::from(json_body_params))
                .unwrap(),
        )
        .await
        .unwrap()
}

pub async fn make_get_refresh_tokens_request(
    router: Router,
    auth_header: &str,
    refresh_token: String,
) -> Response<Body> {
    router
        .oneshot(
            Request::builder()
                .method("GET")
                .uri(format!("/v1/refresh_token?refresh_token={refresh_token}"))
                .header("content-type", "application/json")
                .header("x-forwarded-for", "8.8.8.8")
                .header("Authorization", auth_header)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap()
}

pub fn create_auth_token_with_iat_and_state(
    device: Device,
    iat: u64,
    config: &JwtConfig,
) -> String {
    let claims =
        AccessTokenClaims::from_device(device, "test_jti".to_string(), None, iat, iat + 60);
    jsonwebtoken::encode(
        &jsonwebtoken::Header::default(),
        &claims,
        &config.keys.encoding,
    )
    .expect("Failed to encode test access token")
}

pub async fn fetch_saved_device(pg_pool: &PgPool) -> Device {
    sqlx::query_as!(
        Device,
        r#"
        SELECT
            id, brand, brand_model, device_uuid, serial_number, ethernet_mac_address, wifi_mac_address,
            device_id, consumer_id, country_code, firmware, ifa, ifa_type, iab_tc, consent_string,

            -- Can be simplified to * if we change these columns to not null
            new_user            as "new_user!",
            lma                 as "lma!",
            allow_refresh       as "allow_refresh!",
            current_sign_in_ip, last_sign_in_ip,

            -- Can be simplified to * if we change timestamp columns to timestampz
            current_sign_in_at  AT TIME ZONE 'UTC' as "current_sign_in_at: DateTime<Utc>",
            last_sign_in_at     AT TIME ZONE 'UTC' as "last_sign_in_at: DateTime<Utc>",
            created_at          AT TIME ZONE 'UTC' as "created_at!: DateTime<Utc>",
            updated_at          AT TIME ZONE 'UTC' as "updated_at!: DateTime<Utc>"
        FROM devices
        "#,
    )
    .fetch_optional(pg_pool)
    .await
    .expect("Failed to fetch saved device")
    .expect("Saved device not found")
}

pub async fn fetch_refresh_token(pg_pool: &PgPool) -> RefreshToken {
    sqlx::query_as!(
        RefreshToken,
        r#"
        SELECT
            id,
            token,
            jti,
            device_id,
            exp             AT TIME ZONE 'UTC' as "exp!: DateTime<Utc>",
            created_at      AT TIME ZONE 'UTC' as "created_at!: DateTime<Utc>",
            updated_at      AT TIME ZONE 'UTC' as "updated_at!: DateTime<Utc>"
        FROM refresh_tokens
        "#,
    )
    .fetch_optional(pg_pool)
    .await
    .expect("Failed to fetch saved device")
    .expect("Saved refresh token not found")
}

pub fn build_auth_header(token: &str) -> String {
    format!("Bearer {token}")
}
