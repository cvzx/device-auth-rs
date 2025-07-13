use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use deadpool_redis::redis::AsyncCommands;
use sqlx::PgPool;
use tower::ServiceExt;

use crate::common::{create_test_app, create_test_token_pair, deser_body};
use atenea_rs::models::{RefreshRequest, TokensResponse};

#[sqlx::test(fixtures("devices"))]
async fn post_refresh_token_returns_200(pg_pool: PgPool) {
    let (app, app_state) = create_test_app(pg_pool.clone()).await;

    let device = sqlx::query!("SELECT id, device_uuid FROM devices")
        .fetch_one(&app_state.pg_pool)
        .await
        .expect("Failed to fetch saved device");

    let (access_token, refresh_token) =
        create_test_token_pair(&app_state.pg_pool, &device.device_uuid).await;
    let refresh_token_request = RefreshRequest {
        refresh_token: refresh_token.token.clone(),
    };

    let json_body = serde_json::to_string(&refresh_token_request).unwrap();
    let auth_header = format!("Bearer {}", access_token.token);
    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/v1/refresh_token")
                .header("content-type", "application/json")
                .header("x-forwarded-for", "8.8.8.8")
                .header("Authorization", auth_header)
                .body(Body::from(json_body))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    // Access token from request header should be blacklisted
    let key = format!("blacklist:jti:{}", &access_token.jti);
    let blacklisted_access_token: String = app_state
        .redis_pool
        .get()
        .await
        .expect("Failed acquire connection to Redis")
        .get(key)
        .await
        .expect("Failed fetch key from Redis");

    assert_eq!(blacklisted_access_token, access_token.jti);

    let saved_new_refresh_token = sqlx::query!(
        "SELECT token FROM refresh_tokens WHERE device_id = $1",
        device.id
    )
    .fetch_one(&app_state.pg_pool)
    .await
    .expect("Failed to fetch saved refresh token");

    let response_tokens: TokensResponse = deser_body(response).await;

    assert!(!response_tokens.access_token.is_empty());
    assert_eq!(response_tokens.refresh_token, saved_new_refresh_token.token);
    assert_eq!(response_tokens.token_type, "Bearer");
}
