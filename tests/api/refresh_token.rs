use axum::{http::StatusCode, Router};
use sqlx::PgPool;

use crate::common::{
    build_auth_header, create_test_app, create_test_token_pair, deser_body, fetch_saved_device,
    make_get_refresh_tokens_request, make_post_refresh_tokens_request, make_public_ping_request,
};
use atenea_rs::models::TokensResponse;

struct RefreshTokenTestSetup(Router, String, String);

async fn setup_for_refresh_token_test(pg_pool: &PgPool) -> RefreshTokenTestSetup {
    let (app, app_state) = create_test_app(pg_pool.clone()).await;
    let device = fetch_saved_device(&app_state.pg_pool).await;
    let (access_token, refresh_token) =
        create_test_token_pair(&app_state.pg_pool, &device.device_uuid).await;

    RefreshTokenTestSetup(app, access_token.token, refresh_token.token)
}

#[sqlx::test(fixtures("devices"))]
async fn test_post_refresh_returns_new_tokens(pg_pool: PgPool) {
    let RefreshTokenTestSetup(app, old_access_token, old_refresh_token) =
        setup_for_refresh_token_test(&pg_pool).await;

    let auth_header = build_auth_header(&old_access_token);
    let response = make_post_refresh_tokens_request(app, &auth_header, old_refresh_token).await;
    assert_eq!(response.status(), StatusCode::OK);

    let new_tokens: TokensResponse = deser_body(response).await;
    assert!(!new_tokens.access_token.is_empty());
    assert!(!new_tokens.refresh_token.is_empty());
    assert_eq!(new_tokens.token_type, "Bearer");
}

#[sqlx::test(fixtures("devices"))]
async fn test_get_refresh_returns_new_tokens(pg_pool: PgPool) {
    let RefreshTokenTestSetup(app, old_access_token, old_refresh_token) =
        setup_for_refresh_token_test(&pg_pool).await;

    let auth_header = build_auth_header(&old_access_token);
    let response = make_get_refresh_tokens_request(app, &auth_header, old_refresh_token).await;
    assert_eq!(response.status(), StatusCode::OK);

    let new_tokens: TokensResponse = deser_body(response).await;
    assert!(!new_tokens.access_token.is_empty());
    assert!(!new_tokens.refresh_token.is_empty());
    assert_eq!(new_tokens.token_type, "Bearer");
}

#[sqlx::test(fixtures("devices"))]
async fn test_refresh_invalidates_old_access_token(pg_pool: PgPool) {
    let RefreshTokenTestSetup(app, old_access_token, old_refresh_token) =
        setup_for_refresh_token_test(&pg_pool).await;

    // Refresh tokens
    let auth_header = build_auth_header(&old_access_token);
    let response =
        make_post_refresh_tokens_request(app.clone(), &auth_header, old_refresh_token).await;
    assert_eq!(response.status(), StatusCode::OK);

    // Old access token should now be invalid
    let response = make_public_ping_request(app.clone(), &auth_header).await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[sqlx::test(fixtures("devices"))]
async fn test_refresh_invalidates_old_refresh_token(pg_pool: PgPool) {
    let RefreshTokenTestSetup(app, old_access_token, old_refresh_token) =
        setup_for_refresh_token_test(&pg_pool).await;

    // First refresh should succeed
    let auth_header = build_auth_header(&old_access_token);
    let response =
        make_post_refresh_tokens_request(app.clone(), &auth_header, old_refresh_token.clone())
            .await;
    assert_eq!(response.status(), StatusCode::OK);

    let new_tokens: TokensResponse = deser_body(response).await;

    // Second refresh with old refresh token should fail
    let auth_header = build_auth_header(&new_tokens.access_token);
    let response =
        make_post_refresh_tokens_request(app.clone(), &auth_header, old_refresh_token).await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[sqlx::test(fixtures("devices"))]
async fn test_new_tokens_work_after_refresh(pg_pool: PgPool) {
    let RefreshTokenTestSetup(app, old_access_token, old_refresh_token) =
        setup_for_refresh_token_test(&pg_pool).await;

    // Refresh tokens
    let auth_header = build_auth_header(&old_access_token);
    let response =
        make_post_refresh_tokens_request(app.clone(), &auth_header, old_refresh_token).await;
    assert_eq!(response.status(), StatusCode::OK);

    let new_tokens: TokensResponse = deser_body(response).await;

    // New access token should work
    let auth_header = build_auth_header(&new_tokens.access_token);
    let response = make_public_ping_request(app.clone(), &auth_header).await;
    assert_eq!(response.status(), StatusCode::OK);

    // New refresh token should work for another refresh
    let auth_header = build_auth_header(&new_tokens.access_token);
    let response =
        make_post_refresh_tokens_request(app, &auth_header, new_tokens.refresh_token).await;
    assert_eq!(response.status(), StatusCode::OK);
}
