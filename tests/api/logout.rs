use axum::http::StatusCode;
use sqlx::PgPool;

use crate::common::{create_test_auth_header, make_logout_request};
use crate::common::{TestApp, TestAppBuilder};

struct LogoutTestSetup(TestApp, String);

async fn setup_logout_test(pg_pool: PgPool) -> LogoutTestSetup {
    // device_uuid of device from fixtures
    let device_uuid = "fixture-550e8400-e29b-41d4-a716";

    let app = TestAppBuilder::new().build(pg_pool).await;
    let auth_header = create_test_auth_header(app.state.clone(), device_uuid).await;

    LogoutTestSetup(app, auth_header)
}

#[sqlx::test(fixtures("devices"))]
async fn test_logout_returns_unauthorized_with_invalid_token(pg_pool: PgPool) {
    let LogoutTestSetup(TestApp { router, .. }, ..) = setup_logout_test(pg_pool).await;

    let response = make_logout_request(router, "Bearer invalid-token").await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[sqlx::test(fixtures("devices"))]
async fn test_logout_succeeds_then_token_becomes_invalid(pg_pool: PgPool) {
    let LogoutTestSetup(TestApp { router, .. }, auth_header) = setup_logout_test(pg_pool).await;

    // First logout should succeed
    let response = make_logout_request(router.clone(), &auth_header).await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    // Second logout with same token should fail (token is blacklisted)
    let response = make_logout_request(router, &auth_header).await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}
