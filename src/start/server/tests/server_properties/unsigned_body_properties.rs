use std::sync::Arc;
use std::time::Duration;

use agon_modules::devices::{ACCOUNTS, PAIRING_JOIN};
use axum::body::Body;
use axum::http::{Method, StatusCode};
use proptest::prelude::*;
use tokio::time::Instant;

use crate::support::server_properties::test_client::{
    TestResponse, TestServer,
};
use crate::support::server_properties::upload_body::{
    UploadBody, UploadWatch,
};
use crate::support::server_properties::upload_steps::{
    MEGABYTE, SMALL_BODY, build_paused_runtime,
};

const UNSIGNED_CASES: u32 = 12;
const GIVING_UP_TIME: Duration = Duration::from_secs(11);

fn any_unsigned_path() -> impl Strategy<Value = String> {
    prop_oneof![
        Just(ACCOUNTS.to_owned()),
        Just(PAIRING_JOIN.to_owned()),
        any::<u128>().prop_map(|join_number| {
            let join_id = uuid::Uuid::from_u128(join_number);
            format!("/pairing/join/{join_id}/nonce")
        }),
    ]
}

async fn send_unsigned_body(
    test: &TestServer,
    path: &str,
    body: UploadBody,
) -> TestResponse {
    test.send_unsigned_body(Method::POST, path, Body::new(body))
        .await
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(UNSIGNED_CASES))]

    #[test]
    fn test_from_request_property_a_long_unsigned_body_is_never_begun(
        path in any_unsigned_path(),
        length in SMALL_BODY + 1..8 * MEGABYTE,
    ) {
        let test = TestServer::start();
        let watch = Arc::new(UploadWatch::default());

        let response = build_paused_runtime()?.block_on(async {
            let pause = Duration::ZERO;
            let body = UploadBody::new(length, SMALL_BODY, pause, &watch);
            send_unsigned_body(&test, &path, body).await
        });

        prop_assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
        prop_assert_eq!(watch.count_begun(), 0);
    }

    #[test]
    fn test_from_request_property_a_hidden_length_wins_a_stranger_nothing(
        path in any_unsigned_path(),
        length in 8 * SMALL_BODY..8 * MEGABYTE,
    ) {
        let test = TestServer::start();
        let watch = Arc::new(UploadWatch::default());

        let (response, waited) = build_paused_runtime()?.block_on(async {
            let started_at = Instant::now();
            let pause = Duration::from_secs(1);
            let body = UploadBody::new(length, SMALL_BODY, pause, &watch);
            let body = body.hide_length();
            let response = send_unsigned_body(&test, &path, body).await;
            (response, started_at.elapsed())
        });

        prop_assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
        prop_assert!(waited < Duration::from_secs(4), "{:?}", waited);
    }

    #[test]
    fn test_from_request_property_a_slow_stranger_is_given_up_soon(
        path in any_unsigned_path(),
        length in 2..SMALL_BODY,
        piece_length in 1..SMALL_BODY,
        pause_seconds in 1_u64..200,
    ) {
        let test = TestServer::start();
        let watch = Arc::new(UploadWatch::default());

        let waited = build_paused_runtime()?.block_on(async {
            let started_at = Instant::now();
            let pause = Duration::from_secs(pause_seconds);
            let body = UploadBody::new(length, piece_length, pause, &watch);
            send_unsigned_body(&test, &path, body).await;
            started_at.elapsed()
        });

        prop_assert!(waited <= GIVING_UP_TIME, "{:?}", waited);
        prop_assert_eq!(watch.count_open(), 0);
    }
}
