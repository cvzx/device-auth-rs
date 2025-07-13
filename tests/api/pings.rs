use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use deadpool_redis::redis::AsyncCommands;
use sqlx::PgPool;
use tower::ServiceExt;

use crate::common::{create_test_app, create_test_auth_header, create_test_token_pair};

#[sqlx::test]
async fn private_ping_returns_200(pg_pool: PgPool) {
    let (app, _) = create_test_app(pg_pool).await;

    let response = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/_private/ping")
                .header("content-type", "application/json")
                .header("x-forwarded-for", "127.0.0.1")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
}

#[sqlx::test(fixtures("devices"))]
async fn public_ping_returns_200(pg_pool: PgPool) {
    let (app, app_state) = create_test_app(pg_pool).await;

    let auth_header =
        create_test_auth_header(&app_state.pg_pool, "fixture-550e8400-e29b-41d4-a716").await;

    let response = app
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
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
}

#[sqlx::test(fixtures("devices"))]
async fn public_ping_returns_401_for_malformed_auth_token(pg_pool: PgPool) {
    let (app, _) = create_test_app(pg_pool).await;

    let response = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/v1/ping")
                .header("content-type", "application/json")
                .header("x-forwarded-for", "127.0.0.1")
                .header("Authorization", "malformed token")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[sqlx::test(fixtures("devices"))]
async fn public_ping_returns_401_for_invalid_auth_token(pg_pool: PgPool) {
    let (app, _) = create_test_app(pg_pool).await;

    let response = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/v1/ping")
                .header("content-type", "application/json")
                .header("x-forwarded-for", "127.0.0.1")
                .header("Authorization", "Bearer invalid-token")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[sqlx::test(fixtures("devices"))]
async fn public_ping_returns_401_for_missing_auth_token(pg_pool: PgPool) {
    let (app, _) = create_test_app(pg_pool).await;

    let response = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/v1/ping")
                .header("content-type", "application/json")
                .header("x-forwarded-for", "127.0.0.1")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[sqlx::test(fixtures("devices"))]
async fn public_ping_returns_401_for_blacklisted_auth_token(pg_pool: PgPool) {
    let (app, app_state) = create_test_app(pg_pool).await;
    let (access_token, _) =
        create_test_token_pair(&app_state.pg_pool, "fixture-550e8400-e29b-41d4-a716").await;

    let key = format!("blacklist:jti:{}", &access_token.jti);
    let _: () = app_state
        .redis_pool
        .get()
        .await
        .expect("Failed acquire connection to Redis")
        .set_ex(key, &access_token.jti, 60)
        .await
        .expect("Failed set up key in Redis");

    let auth_header = format!("Bearer {}", access_token.token);

    let response = app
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
        .unwrap();

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}
