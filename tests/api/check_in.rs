use axum::{body::Body, http::StatusCode, Router};
use sqlx::PgPool;

use crate::common::{
    build_auth_header, create_test_app, deser_body, fetch_refresh_token, fetch_saved_device,
    make_check_in_request, make_public_ping_request,
};
use atenea_rs::models::{DeviceParams, TokensResponse};

struct CheckInTestSetup(Router);

async fn setup_for_check_in_test(pg_pool: &PgPool) -> CheckInTestSetup {
    let (app, _) = create_test_app(pg_pool.clone()).await;

    CheckInTestSetup(app)
}

fn create_test_device_params() -> DeviceParams {
    DeviceParams {
        brand: "Samsung".to_string(),
        brand_model: "UN55TU7000".to_string(),
        device_uuid: "550e8400-e29b-41d4-a716-446655440000".to_string(),
        serial_number: "SMT55TU7000ABC123".to_string(),
        ethernet_mac_address: "00:1B:44:11:3A:B7".to_string(),
        wifi_mac_address: Some("02:1B:44:11:3A:B8".to_string()),
        device_id: Some("samsung_tv_001".to_string()),
        consumer_id: Some("user_12345".to_string()),
        country_code: Some("US".to_string()),
        firmware: Some("1.4.2".to_string()),
        ifa: Some("6D92078A-8246-4BA4-AE5B-76104861E7DC".to_string()),
        ifa_type: Some("IDFA".to_string()),
        iab_tc: Some("CPXxRfAPXxRfAAfKABENB-CgAAAAAAAAAAYgAAAAAAAA".to_string()),
        consent_string: Some("1YNN".to_string()),
        new_user: true,
        lma: false,
        allow_refresh: true,
    }
}

#[sqlx::test]
async fn test_check_in_creates_device_and_returns_tokens(pg_pool: PgPool) {
    let CheckInTestSetup(app) = setup_for_check_in_test(&pg_pool).await;

    let device_params = create_test_device_params();
    let response = make_check_in_request(app.clone(), device_params.clone()).await;
    assert_eq!(response.status(), StatusCode::OK);

    // Device should be saved correctly
    let saved_device = fetch_saved_device(&pg_pool).await;
    assert_eq!(saved_device.device_uuid, device_params.device_uuid);
    assert_eq!(saved_device.serial_number, device_params.serial_number);
    assert_eq!(saved_device.current_sign_in_ip, Some("8.8.8.8".to_string()));

    let response_tokens: TokensResponse = deser_body(response).await;

    // Refresh token should be created for saved device
    let saved_refresh_token = fetch_refresh_token(&pg_pool).await;
    assert_eq!(saved_refresh_token.device_id, saved_device.id);

    // Response tokens should be correct
    assert!(!response_tokens.access_token.is_empty());
    assert_eq!(response_tokens.refresh_token, saved_refresh_token.token);
    assert_eq!(response_tokens.token_type, "Bearer");

    // Request to ping endpoint under authorization with new access token should succeed
    let auth_header = build_auth_header(&response_tokens.access_token);
    let response = make_public_ping_request(app, &auth_header).await;
    assert_eq!(response.status(), StatusCode::OK);
}
