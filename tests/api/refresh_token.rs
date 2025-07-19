use axum::{body::Body, http::StatusCode, Router};
use sqlx::PgPool;

use crate::common::{
    create_test_app, create_test_token_pair, deser_body, fetch_saved_device,
    make_post_refresh_tokens_request, make_public_ping_request,
};

use atenea_rs::models::{RefreshRequest, TokensResponse};

struct RefreshTestSetup {
    pub app: Router,
    pub old_access_token: String,
    pub old_refresh_token: String,
}

async fn setup_for_refresh_test(pg_pool: PgPool) -> RefreshTestSetup {
    let (app, app_state) = create_test_app(pg_pool.clone()).await;
    let device = fetch_saved_device(&app_state.pg_pool).await;
    let (access_token, refresh_token) =
        create_test_token_pair(&app_state.pg_pool, &device.device_uuid).await;

    RefreshTestSetup {
        app,
        old_access_token: access_token.token,
        old_refresh_token: refresh_token.token,
    }
}

#[sqlx::test(fixtures("devices"))]
async fn post_refresh_succeeds_and_return_new_tokens(pg_pool: PgPool) {
    let setup = setup_for_refresh_test(pg_pool).await;

    // Refresh request with same refresh token should success and return new tokens
    let request = RefreshRequest {
        refresh_token: setup.old_refresh_token,
    };
    let json_body = serde_json::to_string(&request).unwrap();
    let auth_header = format!("Bearer {}", setup.old_access_token);
    let response =
        make_post_refresh_tokens_request(setup.app, &auth_header, Body::from(json_body)).await;

    assert_eq!(response.status(), StatusCode::OK);
    let new_tokens: TokensResponse = deser_body(response).await;
    assert!(!new_tokens.access_token.is_empty());
    assert!(!new_tokens.refresh_token.is_empty());
    assert_eq!(new_tokens.token_type, "Bearer");
}

#[sqlx::test(fixtures("devices"))]
async fn post_refresh_revokes_old_access_token(pg_pool: PgPool) {
    let setup = setup_for_refresh_test(pg_pool).await;

    // Refresh request with same refresh token should success and return new tokens
    let request = RefreshRequest {
        refresh_token: setup.old_refresh_token.clone(),
    };
    let json_body = serde_json::to_string(&request).unwrap();
    let auth_header = format!("Bearer {}", setup.old_access_token);
    let _ =
        make_post_refresh_tokens_request(setup.app.clone(), &auth_header, Body::from(json_body))
            .await;

    // Request to public ping with old access token should fail
    let auth_header = format!("Bearer {}", setup.old_access_token);
    let response = make_public_ping_request(setup.app, &auth_header).await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[sqlx::test(fixtures("devices"))]
async fn post_refresh_revokes_old_refresh_token(pg_pool: PgPool) {
    let setup = setup_for_refresh_test(pg_pool).await;

    // First refresh request with same refresh token should success and return new tokens
    let request = RefreshRequest {
        refresh_token: setup.old_refresh_token.clone(),
    };
    let json_body = serde_json::to_string(&request).unwrap();
    let auth_header = format!("Bearer {}", setup.old_access_token);
    let response =
        make_post_refresh_tokens_request(setup.app.clone(), &auth_header, Body::from(json_body))
            .await;
    let new_tokens: TokensResponse = deser_body(response).await;

    // Second refresh request with same refresh token should fail
    let request = RefreshRequest {
        refresh_token: setup.old_refresh_token,
    };
    let json_body = serde_json::to_string(&request).unwrap();
    let auth_header = format!("Bearer {}", new_tokens.access_token);
    let response =
        make_post_refresh_tokens_request(setup.app, &auth_header, Body::from(json_body)).await;

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}
