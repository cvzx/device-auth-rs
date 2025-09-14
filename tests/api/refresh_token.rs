use axum::{http::StatusCode, Router};
use chrono::{Duration, Utc};
use jsonwebtoken::{Algorithm, Validation};
use sqlx::PgPool;

use atenea_rs::AppState;

use crate::common::{
    build_auth_header, create_test_app, create_test_token_pair, deser_body, fetch_saved_device,
    make_get_refresh_tokens_request, make_post_refresh_tokens_request, make_public_ping_request,
};
use atenea_rs::models::{AccessTokenClaims, TokensResponse};

struct RefreshTokenTestSetup(Router, String, String, AppState);

async fn setup_for_refresh_token_test(pg_pool: &PgPool) -> RefreshTokenTestSetup {
    let (app, state) = create_test_app(pg_pool.clone()).await;
    let device = fetch_saved_device(pg_pool).await;
    let (access_token, refresh_token) =
        create_test_token_pair(state.clone(), &device.device_uuid).await;

    RefreshTokenTestSetup(app, access_token.token, refresh_token.token, state)
}

#[sqlx::test(fixtures("devices"))]
async fn test_post_refresh_returns_new_tokens(pg_pool: PgPool) {
    let RefreshTokenTestSetup(app, access_token, refresh_token, _state) =
        setup_for_refresh_token_test(&pg_pool).await;

    let auth_header = build_auth_header(&access_token);
    let response = make_post_refresh_tokens_request(app, &auth_header, refresh_token).await;
    assert_eq!(response.status(), StatusCode::OK);

    let TokensResponse {
        access_token,
        refresh_token,
        token_type,
        ..
    } = deser_body(response).await;

    assert!(!access_token.is_empty());
    assert!(!refresh_token.is_empty());
    assert_eq!(token_type, "Bearer");
}

#[sqlx::test(fixtures("devices"))]
async fn test_get_refresh_returns_new_tokens(pg_pool: PgPool) {
    let RefreshTokenTestSetup(app, access_token, refresh_token, _state) =
        setup_for_refresh_token_test(&pg_pool).await;

    let auth_header = build_auth_header(&access_token);
    let response = make_get_refresh_tokens_request(app, &auth_header, refresh_token).await;
    assert_eq!(response.status(), StatusCode::OK);

    let TokensResponse {
        access_token,
        refresh_token,
        token_type,
        ..
    } = deser_body(response).await;

    assert!(!access_token.is_empty());
    assert!(!refresh_token.is_empty());
    assert_eq!(token_type, "Bearer");
}

#[sqlx::test(fixtures("devices"))]
async fn test_refresh_invalidates_old_access_token(pg_pool: PgPool) {
    let RefreshTokenTestSetup(app, access_token, refresh_token, _state) =
        setup_for_refresh_token_test(&pg_pool).await;

    // Refresh tokens
    let auth_header = build_auth_header(&access_token);
    let response = make_post_refresh_tokens_request(app.clone(), &auth_header, refresh_token).await;
    assert_eq!(response.status(), StatusCode::OK);

    // Old access token should now be invalid
    let response = make_public_ping_request(app.clone(), &auth_header).await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[sqlx::test(fixtures("devices"))]
async fn test_refresh_invalidates_old_refresh_token(pg_pool: PgPool) {
    let RefreshTokenTestSetup(app, access_token, refresh_token, _state) =
        setup_for_refresh_token_test(&pg_pool).await;

    // First refresh should succeed
    let auth_header = build_auth_header(&access_token);
    let response =
        make_post_refresh_tokens_request(app.clone(), &auth_header, refresh_token.clone()).await;
    assert_eq!(response.status(), StatusCode::OK);

    let TokensResponse {
        access_token: new_access_token,
        ..
    } = deser_body(response).await;

    // Second refresh with old refresh token should fail
    let auth_header = build_auth_header(&new_access_token);
    let response = make_post_refresh_tokens_request(app.clone(), &auth_header, refresh_token).await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[sqlx::test(fixtures("devices"))]
async fn test_new_tokens_work_after_refresh(pg_pool: PgPool) {
    let RefreshTokenTestSetup(app, access_token, refresh_token, _state) =
        setup_for_refresh_token_test(&pg_pool).await;

    // Refresh tokens
    let auth_header = build_auth_header(&access_token);
    let response = make_post_refresh_tokens_request(app.clone(), &auth_header, refresh_token).await;
    assert_eq!(response.status(), StatusCode::OK);

    let TokensResponse {
        access_token: new_access_token,
        refresh_token: new_refresh_token,
        ..
    } = deser_body(response).await;

    // New access token should work
    let auth_header = build_auth_header(&new_access_token);
    let response = make_public_ping_request(app.clone(), &auth_header).await;
    assert_eq!(response.status(), StatusCode::OK);

    // New refresh token should work for another refresh
    let auth_header = build_auth_header(&new_access_token);
    let response = make_post_refresh_tokens_request(app, &auth_header, new_refresh_token).await;

    assert_eq!(response.status(), StatusCode::OK);
}

#[sqlx::test(fixtures("devices"))]
async fn test_refresh_allows_expired_access_token(pg_pool: PgPool) {
    let RefreshTokenTestSetup(app, accesss_token, refresh_token, state) =
        setup_for_refresh_token_test(&pg_pool).await;

    let expired_token = expire_token(&accesss_token, &state);
    let auth_header = build_auth_header(&expired_token);
    let response = make_get_refresh_tokens_request(app, &auth_header, refresh_token).await;

    assert_eq!(response.status(), StatusCode::OK);
}

fn expire_token(access_token: &str, state: &AppState) -> String {
    // Disable validation for decoding
    let mut validation = Validation::new(Algorithm::HS256);
    validation.insecure_disable_signature_validation();
    validation.validate_exp = false;
    validation.validate_aud = false;

    let token_data = jsonwebtoken::decode::<AccessTokenClaims>(
        access_token,
        &state.jwt_config.keys.decoding,
        &validation,
    )
    .expect("Failed to decode test token");

    let mut claims = token_data.claims;

    let expired_iat = (Utc::now() - Duration::days(1)).timestamp() as u64;
    claims.iat = expired_iat;
    claims.exp = expired_iat + 60;

    jsonwebtoken::encode(
        &jsonwebtoken::Header::default(),
        &claims,
        &state.jwt_config.keys.encoding,
    )
    .expect("Failed to encode expired test token")
}
