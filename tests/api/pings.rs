use axum::{
    body::Body,
    http::{Request, Response, StatusCode},
    Router,
};
use sqlx::PgPool;
use tower::ServiceExt;

use crate::common::{
    build_auth_header, create_test_app, create_test_token_pair, make_logout_request,
    make_public_ping_request,
};

struct PingTestSetup(Router, String);

async fn setup_for_ping_test(pg_pool: &PgPool) -> PingTestSetup {
    let (app, state) = create_test_app(pg_pool.clone()).await;
    // device_uuid from fixtures
    let device_uuid = "fixture-550e8400-e29b-41d4-a716";
    let (access_token, _) = create_test_token_pair(state, device_uuid).await;

    PingTestSetup(app, access_token.token)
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

async fn make_public_ping_request_with_access_token_in_query(
    app: Router,
    access_token: &str,
) -> Response<Body> {
    app.oneshot(
        Request::builder()
            .method("GET")
            .uri(format!("/v1/ping?access_token={access_token}"))
            .header("content-type", "application/json")
            .header("x-forwarded-for", "127.0.0.1")
            .body(Body::empty())
            .unwrap(),
    )
    .await
    .unwrap()
}

#[sqlx::test(fixtures("devices"))]
async fn test_private_ping_returns_ok_without_auth(pg_pool: PgPool) {
    let PingTestSetup(app, _) = setup_for_ping_test(&pg_pool).await;

    let response = make_private_ping_request(app).await;
    assert_eq!(response.status(), StatusCode::OK);
}

#[sqlx::test(fixtures("devices"))]
async fn test_public_ping_returns_ok_with_valid_auth(pg_pool: PgPool) {
    let PingTestSetup(app, access_token) = setup_for_ping_test(&pg_pool).await;

    let auth_header = build_auth_header(&access_token);
    let response = make_public_ping_request(app, &auth_header).await;
    assert_eq!(response.status(), StatusCode::OK);
}

#[sqlx::test(fixtures("devices"))]
async fn test_public_ping_returns_unauthorized_with_malformed_token(pg_pool: PgPool) {
    let PingTestSetup(app, _) = setup_for_ping_test(&pg_pool).await;

    let response = make_public_ping_request(app, "malformed token").await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[sqlx::test(fixtures("devices"))]
async fn test_public_ping_returns_unauthorized_with_invalid_bearer_token(pg_pool: PgPool) {
    let PingTestSetup(app, _) = setup_for_ping_test(&pg_pool).await;

    let response = make_public_ping_request(app, "Bearer invalid-token").await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[sqlx::test(fixtures("devices"))]
async fn test_public_ping_returns_unauthorized_without_auth_header(pg_pool: PgPool) {
    let PingTestSetup(app, _) = setup_for_ping_test(&pg_pool).await;

    let response = make_public_ping_request_without_auth(app).await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[sqlx::test(fixtures("devices"))]
async fn test_public_ping_returns_unauthorized_with_blacklisted_token(pg_pool: PgPool) {
    let PingTestSetup(app, access_token) = setup_for_ping_test(&pg_pool).await;

    // Logout
    let auth_header = build_auth_header(&access_token);
    let response = make_logout_request(app.clone(), &auth_header).await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    // Old access token should now be invalid
    let response = make_public_ping_request(app.clone(), &auth_header).await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[sqlx::test(fixtures("devices"))]
async fn test_public_ping_returns_ok_with_access_token_in_query_params(pg_pool: PgPool) {
    let PingTestSetup(app, access_token) = setup_for_ping_test(&pg_pool).await;

    let response = make_public_ping_request_with_access_token_in_query(app, &access_token).await;
    assert_eq!(response.status(), StatusCode::OK);
}
