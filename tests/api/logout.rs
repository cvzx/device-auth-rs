use axum::http::{Request, Response};
use axum::Router;
use axum::{body::Body, http::StatusCode};
use sqlx::PgPool;
use tower::ServiceExt;

use crate::common::{create_test_app, create_test_auth_header};

const TEST_DEVICE_UUID: &str = "fixture-550e8400-e29b-41d4-a716";

#[sqlx::test(fixtures("devices"))]
async fn logout_returns_204(pg_pool: PgPool) {
    let (app, app_state) = create_test_app(pg_pool.clone()).await;
    let auth_header = create_test_auth_header(&app_state.pg_pool, TEST_DEVICE_UUID).await;

    // First logout should success
    let response = make_logout_request(app.clone(), &auth_header).await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    // Second logout with same token should fail
    let response = make_logout_request(app.clone(), &auth_header).await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

async fn make_logout_request(router: Router, auth_header: &str) -> Response<Body> {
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
