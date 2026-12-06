use axum::http::{Request, Response, StatusCode};
use axum::{body::Body, extract::ConnectInfo, Router};
use sqlx::PgPool;
use std::net::SocketAddr;
use tower::ServiceExt;

use device_auth::models::{CheckInRequest, DeviceParams, TokensResponse};

use crate::common::{
    build_auth_header, deser_body, fetch_refresh_token, fetch_saved_device,
    make_public_ping_request,
};
use crate::common::{TestApp, TestAppBuilder};

const TEST_SOCKET_ADDR: &str = "1.2.3.4:12345";
const TEST_FORWARDED_IPS: &str = "203.0.113.195, 198.51.100.178, 192.0.2.146";

struct CheckInTestSetup(TestApp);

async fn setup_check_in_test(pg_pool: PgPool) -> CheckInTestSetup {
    let app = TestAppBuilder::new().build(pg_pool).await;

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

pub async fn make_check_in_request(
    router: Router,
    device_params: DeviceParams,
    x_forwarded_for: Option<&str>,
) -> Response<Body> {
    let request = CheckInRequest {
        device: device_params,
    };
    let json_body = serde_json::to_string(&request).unwrap();

    let mut builder = Request::builder()
        .method("POST")
        .uri("/v1/check_in")
        .header("content-type", "application/json")
        .extension(ConnectInfo(TEST_SOCKET_ADDR.parse::<SocketAddr>().unwrap()));

    if let Some(x_forwarded_for) = x_forwarded_for {
        builder = builder.header("X-Forwarded-for", x_forwarded_for);
    }

    let req = builder.body(Body::from(json_body)).unwrap();

    router.oneshot(req).await.unwrap()
}

#[sqlx::test]
async fn test_check_in_creates_device_and_returns_tokens(pg_pool: PgPool) {
    let CheckInTestSetup(TestApp { router, state }) = setup_check_in_test(pg_pool).await;

    let device_params = create_test_device_params();
    let response = make_check_in_request(router.clone(), device_params.clone(), None).await;
    assert_eq!(response.status(), StatusCode::OK);

    // Device should be saved correctly
    let saved_device = fetch_saved_device(&state.pg_pool).await;
    assert_eq!(saved_device.device_uuid, device_params.device_uuid);
    assert_eq!(saved_device.serial_number, device_params.serial_number);

    let response_tokens: TokensResponse = deser_body(response).await;

    // Refresh token should be created for saved device
    let saved_refresh_token = fetch_refresh_token(&state.pg_pool).await;
    assert_eq!(saved_refresh_token.device_id, saved_device.id);

    // Response tokens should be correct
    assert!(!response_tokens.access_token.is_empty());
    assert_eq!(response_tokens.refresh_token, saved_refresh_token.token);
    assert_eq!(response_tokens.token_type, "Bearer");

    // Request to ping endpoint under authorization with new access token should succeed
    let auth_header = build_auth_header(&response_tokens.access_token);
    let response = make_public_ping_request(router, &auth_header).await;
    assert_eq!(response.status(), StatusCode::OK);
}

mod ip_extraction {
    use super::*;

    #[sqlx::test]
    async fn uses_leftmost_forwarded_ip_when_it_present(pg_pool: PgPool) {
        let CheckInTestSetup(TestApp { router, state }) = setup_check_in_test(pg_pool).await;

        let device_params = create_test_device_params();
        let response = make_check_in_request(router, device_params, Some(TEST_FORWARDED_IPS)).await;
        assert_eq!(response.status(), StatusCode::OK);

        let saved_device = fetch_saved_device(&state.pg_pool).await;
        assert_eq!(
            saved_device.current_sign_in_ip,
            Some("203.0.113.195".to_string())
        );
    }

    #[sqlx::test]
    async fn falls_back_to_connect_info_when_no_x_forwarded_for(pg_pool: PgPool) {
        let CheckInTestSetup(TestApp { router, state }) = setup_check_in_test(pg_pool).await;

        let device_params = create_test_device_params();
        let response = make_check_in_request(
            router,
            device_params,
            None, // No X-Forwarded-For
        )
        .await;

        assert_eq!(response.status(), StatusCode::OK);

        let saved_device = fetch_saved_device(&state.pg_pool).await;
        assert_eq!(saved_device.current_sign_in_ip, Some("1.2.3.4".to_string()));
    }
}
