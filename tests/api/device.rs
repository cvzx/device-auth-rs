use axum::http::StatusCode;
use sqlx::PgPool;

use crate::common::{create_test_app, create_test_auth_header, deser_body};
use crate::common::{fetch_saved_device, make_device_request};
use atenea_rs::models::DeviceResponse;

#[sqlx::test(fixtures("devices"))]
async fn device_returns_200(pg_pool: PgPool) {
    let (app, app_state) = create_test_app(pg_pool.clone()).await;

    let device = fetch_saved_device(&app_state.pg_pool).await;
    let auth_header = create_test_auth_header(&app_state.pg_pool, &device.device_uuid).await;

    let response = make_device_request(app, &auth_header).await;
    assert_eq!(response.status(), StatusCode::OK);

    let response_device: DeviceResponse = deser_body(response).await;
    assert_eq!(response_device.device_uuid, device.device_uuid,);
    assert_eq!(response_device.serial_number, device.serial_number);
}

#[sqlx::test(fixtures("devices"))]
async fn device_returns_401_for_invalid_auth_token(pg_pool: PgPool) {
    let (app, _) = create_test_app(pg_pool.clone()).await;

    let response = make_device_request(app, "Bearer invalid-token").await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

// TODO: This solution is to migrate current device information.
// It should be removed after all tokens have been migrated.
#[sqlx::test(fixtures("devices"))]
async fn device_returns_200_and_create_default_device(pg_pool: PgPool) {
    let (app, app_state) = create_test_app(pg_pool.clone()).await;

    let device = fetch_saved_device(&app_state.pg_pool).await;
    let device_uuid = device.device_uuid;
    let auth_header = create_test_auth_header(&app_state.pg_pool, &device_uuid).await;

    // Delete all existing devices
    sqlx::query!("TRUNCATE devices CASCADE")
        .execute(&app_state.pg_pool)
        .await
        .expect("Failed to truncate devices");

    let response = make_device_request(app, &auth_header).await;
    assert_eq!(response.status(), StatusCode::OK);

    let response_device: DeviceResponse = deser_body(response).await;
    assert_eq!(response_device.device_uuid, device_uuid,);
    assert_eq!(response_device.serial_number, "undefined_serial_number");
    assert_eq!(
        response_device.ethernet_mac_address,
        "undefined_ethernet_mac_address"
    );
}
