use axum::http::{Method, StatusCode};
use chrono::{DateTime, TimeDelta, Utc};
use proptest::prelude::*;

use crate::support::server_properties::fixtures::{Account, create_account};
use crate::support::server_properties::test_client::{
    TestResponse, TestServer, block_on, sign_headers,
};

async fn list_projects_signed_at(
    test: &TestServer,
    account: &Account,
    timestamp: DateTime<Utc>,
) -> TestResponse {
    let path = "/projects";
    let header_values =
        sign_headers(&account.owner, &Method::GET, path, &[], timestamp);
    test.send_with_headers(Method::GET, path, Vec::new(), &header_values)
        .await
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(6))]

    #[test]
    fn test_signed_request_property_accepts_timestamps_inside_window(
        offset_seconds in -299_i64..299,
    ) {
        let test = TestServer::start();
        let response = block_on(async {
            let account = create_account(&test).await;
            let timestamp = test.now() + TimeDelta::seconds(offset_seconds);
            list_projects_signed_at(&test, &account, timestamp).await
        });

        prop_assert_eq!(response.status, StatusCode::OK);
    }
}

#[test]
fn replayed_requests_are_rejected() {
    let test = TestServer::start();
    let (first_status, replay_status) = block_on(async {
        let account = create_account(&test).await;
        let header_values = sign_headers(
            &account.owner,
            &Method::GET,
            "/projects",
            &[],
            test.now(),
        );
        let first_response = test
            .send_with_headers(
                Method::GET,
                "/projects",
                Vec::new(),
                &header_values,
            )
            .await;
        let replay_response = test
            .send_with_headers(
                Method::GET,
                "/projects",
                Vec::new(),
                &header_values,
            )
            .await;
        (first_response.status, replay_response.status)
    });

    assert_eq!(first_status, StatusCode::OK);
    assert_eq!(replay_status, StatusCode::UNAUTHORIZED);
}

#[test]
fn health_needs_no_signature() {
    let test = TestServer::start();
    let response =
        block_on(test.send_unsigned(Method::GET, "/health", Vec::new()));

    assert_eq!(response.status, StatusCode::OK);
}
