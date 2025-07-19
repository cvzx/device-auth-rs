use axum::{body::Body, http::StatusCode};
use sqlx::PgPool;

use crate::common::{
    create_test_app, deser_body, fetch_refresh_token, fetch_saved_device, make_check_in_request,
    make_public_ping_request,
};
use atenea_rs::models::{CheckInRequest, DeviceParams, TokensResponse};

#[sqlx::test]
async fn check_in_returns_200(pg_pool: PgPool) {
    let (app, app_state) = create_test_app(pg_pool.clone()).await;

    let device_params = DeviceParams {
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
    };

    let request = CheckInRequest {
        device: device_params,
    };

    let json_body = serde_json::to_string(&request).unwrap();
    let response = make_check_in_request(app.clone(), Body::from(json_body)).await;
    assert_eq!(response.status(), StatusCode::OK);

    // Device should be saved correctly
    let saved_device = fetch_saved_device(&app_state.pg_pool).await;
    assert_eq!(saved_device.device_uuid, request.device.device_uuid);
    assert_eq!(saved_device.serial_number, request.device.serial_number);
    assert_eq!(saved_device.current_sign_in_ip, Some("8.8.8.8".to_string()));

    let response_tokens: TokensResponse = deser_body(response).await;

    // Refresh token should be created for saved device
    let saved_refresh_token = fetch_refresh_token(&app_state.pg_pool).await;
    assert_eq!(saved_refresh_token.device_id, saved_device.id,);

    // Response tokens should be correct
    assert!(!response_tokens.access_token.is_empty());
    assert_eq!(response_tokens.refresh_token, saved_refresh_token.token,);
    assert_eq!(response_tokens.token_type, "Bearer");

    // Request to ping endpoint under authorization with new access token should success
    let auth_header = format!("Bearer {}", response_tokens.access_token);
    let response = make_public_ping_request(app, &auth_header).await;
    assert_eq!(response.status(), StatusCode::OK);
}
