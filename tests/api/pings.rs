use axum::{
    body::Body,
    http::{Request, Response, StatusCode},
    Router,
};
use sqlx::PgPool;
use tower::ServiceExt;

use crate::common::{
    create_test_app, create_test_auth_header, make_logout_request, make_public_ping_request,
};

struct PingTestSetup(Router);

async fn setup_for_ping_test(pg_pool: &PgPool) -> PingTestSetup {
    let (app, _) = create_test_app(pg_pool.clone()).await;

    PingTestSetup(app)
}

async fn make_private_ping_request(app: Router) -> Response<Body> {
    app.oneshot(
        Request::builder()
            .method("GET")
            .uri("/_private/ping")
            .header("content-type", "application/json")
            .header("x-forwarded-for", "127.0.0.1")
            .body(Body::empty())
            .unwrap(),
    )
    .await
    .unwrap()
}

async fn make_public_ping_request_without_auth(app: Router) -> Response<Body> {
    app.oneshot(
        Request::builder()
            .method("GET")
            .uri("/v1/ping")
            .header("content-type", "application/json")
            .header("x-forwarded-for", "127.0.0.1")
            .body(Body::empty())
            .unwrap(),
    )
    .await
    .unwrap()
}

#[sqlx::test]
async fn test_private_ping_returns_ok_without_auth(pg_pool: PgPool) {
    let (app, _) = create_test_app(pg_pool).await;

    let response = make_private_ping_request(app).await;
    assert_eq!(response.status(), StatusCode::OK);
}

#[sqlx::test(fixtures("devices"))]
async fn test_public_ping_returns_ok_with_valid_auth(pg_pool: PgPool) {
    let PingTestSetup(app) = setup_for_ping_test(&pg_pool).await;

    // device_uuid from fixtures
    let device_uuid = "fixture-550e8400-e29b-41d4-a716";
    let auth_header = create_test_auth_header(&pg_pool, device_uuid).await;

    let response = make_public_ping_request(app, &auth_header).await;
    assert_eq!(response.status(), StatusCode::OK);
}

#[sqlx::test(fixtures("devices"))]
async fn test_public_ping_returns_unauthorized_with_malformed_token(pg_pool: PgPool) {
    let (app, _) = create_test_app(pg_pool).await;

    let response = make_public_ping_request(app, "malformed token").await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[sqlx::test(fixtures("devices"))]
async fn test_public_ping_returns_unauthorized_with_invalid_bearer_token(pg_pool: PgPool) {
    let (app, _) = create_test_app(pg_pool).await;

    let response = make_public_ping_request(app, "Bearer invalid-token").await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[sqlx::test(fixtures("devices"))]
async fn test_public_ping_returns_unauthorized_without_auth_header(pg_pool: PgPool) {
    let (app, _) = create_test_app(pg_pool).await;

    let response = make_public_ping_request_without_auth(app).await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[sqlx::test(fixtures("devices"))]
async fn test_public_ping_returns_unauthorized_with_blacklisted_token(pg_pool: PgPool) {
    let PingTestSetup(app) = setup_for_ping_test(&pg_pool).await;

    // device_uuid from fixtures
    let device_uuid = "fixture-550e8400-e29b-41d4-a716";
    let auth_header = create_test_auth_header(&pg_pool, device_uuid).await;

    let response = make_logout_request(app.clone(), &auth_header).await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    let response = make_public_ping_request(app.clone(), &auth_header).await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}
