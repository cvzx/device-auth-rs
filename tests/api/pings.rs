use axum::body::Body;
use axum::http::{Request, Response, StatusCode};
use axum::Router;
use chrono::{Duration, Utc};
use jsonwebtoken::{Algorithm, Validation};
use sqlx::PgPool;
use tokio::time::{sleep, Duration as TokioDuration};
use tower::ServiceExt;

use device_auth::config::JwtConfig;
use device_auth::models::{AccessToken, AccessTokenClaims};

use crate::common::{
    build_auth_header, create_auth_token_with_iat_and_state, create_test_token_pair,
    fetch_saved_device, make_logout_request, make_public_ping_request,
};
use crate::common::{TestApp, TestAppBuilder};

struct PingTestSetup(TestApp, String);

async fn setup_ping_test(pg_pool: PgPool) -> PingTestSetup {
    let app = TestAppBuilder::new().build(pg_pool).await;

    // device_uuid from fixtures
    let device_uuid = "fixture-550e8400-e29b-41d4-a716";
    let (access_token, _) = create_test_token_pair(app.state.clone(), device_uuid).await;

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

mod private_endpoint {
    use super::*;

    #[sqlx::test(fixtures("devices"))]
    async fn test_returns_ok_without_auth(pg_pool: PgPool) {
        let PingTestSetup(TestApp { router, .. }, ..) = setup_ping_test(pg_pool).await;

        let response = make_private_ping_request(router).await;
        assert_eq!(response.status(), StatusCode::OK);
    }
}

mod auth_validation {
    use super::*;

    #[sqlx::test(fixtures("devices"))]
    async fn test_returns_ok_with_valid_auth(pg_pool: PgPool) {
        let PingTestSetup(TestApp { router, .. }, access_token) = setup_ping_test(pg_pool).await;

        let auth_header = build_auth_header(&access_token);
        let response = make_public_ping_request(router, &auth_header).await;
        assert_eq!(response.status(), StatusCode::OK);
    }

    #[sqlx::test(fixtures("devices"))]
    async fn test_returns_unauthorized_with_malformed_token(pg_pool: PgPool) {
        let PingTestSetup(TestApp { router, .. }, ..) = setup_ping_test(pg_pool).await;

        let response = make_public_ping_request(router, "malformed token").await;
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }

    #[sqlx::test(fixtures("devices"))]
    async fn test_returns_unauthorized_with_invalid_bearer_token(pg_pool: PgPool) {
        let PingTestSetup(TestApp { router, .. }, ..) = setup_ping_test(pg_pool).await;

        let response = make_public_ping_request(router, "Bearer invalid-token").await;
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }

    #[sqlx::test(fixtures("devices"))]
    async fn test_returns_unauthorized_without_auth_header(pg_pool: PgPool) {
        let PingTestSetup(TestApp { router, .. }, ..) = setup_ping_test(pg_pool).await;

        let response = make_public_ping_request_without_auth(router).await;
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }
}

mod token_blacklisting {
    use super::*;

    #[sqlx::test(fixtures("devices"))]
    async fn test_rejects_blacklisted_token(pg_pool: PgPool) {
        let PingTestSetup(TestApp { router, .. }, access_token) = setup_ping_test(pg_pool).await;

        // Logout
        let auth_header = build_auth_header(&access_token);
        let response = make_logout_request(router.clone(), &auth_header).await;
        assert_eq!(response.status(), StatusCode::NO_CONTENT);

        // Old access token should now be invalid
        let response = make_public_ping_request(router, &auth_header).await;
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }

    #[sqlx::test(fixtures("devices"))]
    async fn test_accepts_during_grace_period(pg_pool: PgPool) {
        let grace_period = 1;

        // Enable blacklisted token_graceful period
        let TestApp { router, state } = TestAppBuilder::new()
            .with_jwt_blacklisted_token_graceful(grace_period)
            .build(pg_pool)
            .await;

        let device_uuid = "fixture-550e8400-e29b-41d4-a716";
        let (AccessToken { token, .. }, ..) =
            create_test_token_pair(state.clone(), device_uuid).await;

        // Logout
        let auth_header = build_auth_header(&token);
        let response = make_logout_request(router.clone(), &auth_header).await;
        assert_eq!(response.status(), StatusCode::NO_CONTENT);

        // Old access token should be valid during grace period
        let response = make_public_ping_request(router.clone(), &auth_header).await;
        assert_eq!(response.status(), StatusCode::OK);

        sleep(TokioDuration::from_secs(grace_period)).await;

        // Old access token should be invalid after grace period
        let response = make_public_ping_request(router.clone(), &auth_header).await;
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }
}

mod query_param_auth {
    use super::*;

    #[sqlx::test(fixtures("devices"))]
    async fn test_accepts_token_in_query(pg_pool: PgPool) {
        let PingTestSetup(TestApp { router, .. }, access_token) = setup_ping_test(pg_pool).await;

        let response =
            make_public_ping_request_with_access_token_in_query(router, &access_token).await;
        assert_eq!(response.status(), StatusCode::OK);
    }
}

mod token_iss_validation {
    use super::*;

    #[sqlx::test(fixtures("devices"))]
    async fn test_accepts_token_without_iss(pg_pool: PgPool) {
        let PingTestSetup(TestApp { router, state }, ..) = setup_ping_test(pg_pool).await;

        let device = fetch_saved_device(&state.pg_pool).await;
        let iat = Utc::now().timestamp() as u64;
        let token = create_auth_token_with_iat_and_state(device, iat, &state.settings.jwt);

        let response = make_public_ping_request_with_access_token_in_query(router, &token).await;
        assert_eq!(response.status(), StatusCode::OK);
    }
}

mod token_verify_expiration {
    use super::*;

    #[sqlx::test(fixtures("devices"))]
    async fn test_accepts_expired_token_if_verify_expiration_disabled(pg_pool: PgPool) {
        // Disable verifying token expiration
        let TestApp { router, state } = TestAppBuilder::new()
            .with_jwt_expiration(false)
            .build(pg_pool)
            .await;

        // Generate expired token
        let device_uuid = "fixture-550e8400-e29b-41d4-a716";
        let (access_token, _) = create_test_token_pair(state.clone(), device_uuid).await;
        let expired_token = expire_token(&access_token.token, &state.settings.jwt);

        let response =
            make_public_ping_request_with_access_token_in_query(router, &expired_token).await;
        assert_eq!(response.status(), StatusCode::OK);
    }

    #[sqlx::test(fixtures("devices"))]
    async fn test_rejects_expired_token_if_verify_expiration_enabled(pg_pool: PgPool) {
        // Enable verifying token expiration
        let TestApp { router, state } = TestAppBuilder::new()
            .with_jwt_expiration(true)
            .build(pg_pool)
            .await;

        // Generate expired token
        let device_uuid = "fixture-550e8400-e29b-41d4-a716";
        let (AccessToken { token, .. }, _) =
            create_test_token_pair(state.clone(), device_uuid).await;
        let expired_token = expire_token(&token, &state.settings.jwt);

        let response =
            make_public_ping_request_with_access_token_in_query(router, &expired_token).await;
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }
}

fn expire_token(access_token: &str, config: &JwtConfig) -> String {
    // Disable validation for decoding
    let mut validation = Validation::new(Algorithm::HS256);
    validation.insecure_disable_signature_validation();
    validation.validate_exp = false;
    validation.validate_aud = false;

    let token_data =
        jsonwebtoken::decode::<AccessTokenClaims>(access_token, &config.keys.decoding, &validation)
            .expect("Failed to decode test token");

    let mut claims = token_data.claims;

    let expired_iat = (Utc::now() - Duration::days(1)).timestamp() as u64;
    claims.iat = expired_iat;
    claims.exp = expired_iat + 60;

    jsonwebtoken::encode(
        &jsonwebtoken::Header::default(),
        &claims,
        &config.keys.encoding,
    )
    .expect("Failed to encode expired test token")
}
