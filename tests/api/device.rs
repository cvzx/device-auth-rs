use axum::{http::StatusCode, Router};
use sqlx::PgPool;

use crate::common::{create_test_app, create_test_auth_header, deser_body};
use crate::common::{fetch_saved_device, make_device_request};
use atenea_rs::models::{Device, DeviceResponse};

struct DeviceTestSetup(Router, Device, String);

async fn setup_for_device_test(pg_pool: &PgPool) -> DeviceTestSetup {
    let (app, app_state) = create_test_app(pg_pool.clone()).await;
    let device = fetch_saved_device(&app_state.pg_pool).await;
    let auth_header = create_test_auth_header(&app_state.pg_pool, &device.device_uuid).await;

    DeviceTestSetup(app, device, auth_header)
}

#[sqlx::test(fixtures("devices"))]
async fn test_device_returns_unauthorized_with_invalid_token(pg_pool: PgPool) {
    let (app, _) = create_test_app(pg_pool.clone()).await;

    let response = make_device_request(app, "Bearer invalid-token").await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[sqlx::test(fixtures("devices"))]
async fn test_device_returns_device_info(pg_pool: PgPool) {
    let DeviceTestSetup(app, device, auth_header) = setup_for_device_test(&pg_pool).await;

    let response = make_device_request(app, &auth_header).await;
    assert_eq!(response.status(), StatusCode::OK);

    let response_device: DeviceResponse = deser_body(response).await;
    assert_eq!(response_device.device_uuid, device.device_uuid);
    assert_eq!(response_device.serial_number, device.serial_number);
}

// TODO: This solution is to migrate current device information.
// It should be removed after all tokens have been migrated.
#[sqlx::test(fixtures("devices"))]
async fn test_device_creates_default_device_when_device_not_found(pg_pool: PgPool) {
    let DeviceTestSetup(app, device, auth_header) = setup_for_device_test(&pg_pool).await;

    // Delete all existing devices
    sqlx::query!("TRUNCATE devices CASCADE")
        .execute(&pg_pool)
        .await
        .expect("Failed to truncate devices");

    let response = make_device_request(app, &auth_header).await;
    assert_eq!(response.status(), StatusCode::OK);

    let response_device: DeviceResponse = deser_body(response).await;
    assert_eq!(response_device.device_uuid, device.device_uuid);
    assert_eq!(response_device.serial_number, "undefined_serial_number");
    assert_eq!(
        response_device.ethernet_mac_address,
        "undefined_ethernet_mac_address"
    );
}
