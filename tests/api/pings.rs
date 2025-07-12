use axum::http::{Request, Response};
use axum::Router;
use axum::{body::Body, http::StatusCode};
use sqlx::PgPool;
use tower::ServiceExt;

use crate::common::{create_test_app, create_test_auth_header};

#[sqlx::test]
async fn private_ping_returns_200(pg_pool: PgPool) {
    let app = create_test_app(pg_pool).await;

    let response = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/_private/ping")
                .header("content-type", "application/json")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
}

#[sqlx::test(fixtures("devices"))]
async fn public_ping_returns_200(pg_pool: PgPool) {
    let auth_header = create_test_auth_header(&pg_pool, "fixture-550e8400-e29b-41d4-a716").await;
    let app = create_test_app(pg_pool).await;

    let response = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/v1/ping")
                .header("content-type", "application/json")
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
    let app = create_test_app(pg_pool).await;

    let response = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/v1/ping")
                .header("content-type", "application/json")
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
    let app = create_test_app(pg_pool).await;

    let response = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/v1/ping")
                .header("content-type", "application/json")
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
    let app = create_test_app(pg_pool).await;

    let response = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/v1/ping")
                .header("content-type", "application/json")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}
