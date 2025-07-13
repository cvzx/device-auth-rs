use axum::http::{Request, Response};
use axum::{body::Body, http::StatusCode};
use sqlx::PgPool;
use tower::ServiceExt;

use crate::common::create_test_app;
use atenea_rs::models::{CheckInRequest, DeviceParams, TokensResponse};

#[sqlx::test]
async fn check_in_returns_200(pg_pool: PgPool) {
    let app = create_test_app(pg_pool.clone()).await;

    let check_in_request = CheckInRequest {
        device: DeviceParams {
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
        },
    };

    let json_body = serde_json::to_string(&check_in_request).unwrap();

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/v1/check_in")
                .header("content-type", "application/json")
                .header("x-forwarded-for", "127.0.0.1")
                .body(Body::from(json_body))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let saved_device = sqlx::query!("SELECT id, device_uuid, serial_number FROM devices")
        .fetch_one(&pg_pool)
        .await
        .expect("Failed to fetch saved device");

    assert_eq!(
        saved_device.device_uuid,
        check_in_request.device.device_uuid
    );
    assert_eq!(
        saved_device.serial_number,
        check_in_request.device.serial_number
    );

    let saved_refresh_token = sqlx::query!("SELECT device_id, token FROM refresh_tokens")
        .fetch_one(&pg_pool)
        .await
        .expect("Failed to fetch saved refresh token");

    assert_eq!(saved_refresh_token.device_id, saved_device.id,);

    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let response_tokens: TokensResponse = serde_json::from_slice(&body_bytes)
        .expect("Failed to deserialize response into TokensResponse");

    assert!(!response_tokens.access_token.is_empty());
    assert_eq!(response_tokens.refresh_token, saved_refresh_token.token,);
    assert_eq!(response_tokens.token_type, "Bearer");
}
