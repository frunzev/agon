use std::sync::Arc;
use std::time::Duration;

use agon_modules::devices::ACCOUNTS;
use axum::body::Body;
use axum::http::{Method, StatusCode};
use chrono::TimeDelta;
use proptest::prelude::*;
use tokio::task::JoinSet;
use tokio::time::{Instant, sleep};

use crate::support::server_properties::test_client::{
    TestResponse, TestServer,
};
use crate::support::server_properties::upload_body::{
    UploadBody, UploadWatch,
};
use crate::support::server_properties::upload_steps::{
    MEGABYTE, SETTLING_TIME, SMALL_BODY, UploadTrial, build_paused_runtime,
    stall_bodies, upload_with,
};

const WAITING_CASES: u32 = 8;
const UNSIGNED_BODIES_AT_ONCE: usize = 16;
const UNSIGNED_GIVING_UP_TIME: Duration = Duration::from_secs(11);
const GIVING_UP_TIME: Duration = Duration::from_secs(65);
const SIGNATURE_LIFETIME_SECONDS: u64 = 300;
const STEADY_PAUSE: Duration = Duration::from_secs(4);
const SLOW_PAUSE_SECONDS: u64 = 20;
const ARRIVED_TOO_LATE: &str = "the request arrived too late";

fn begin_unsigned_uploads(
    test: &Arc<TestServer>,
    bodies: Vec<UploadBody>,
) -> JoinSet<TestResponse> {
    let mut uploads = JoinSet::new();
    for body in bodies {
        let test = Arc::clone(test);
        uploads.spawn(async move {
            let body = Body::new(body);
            test.send_unsigned_body(Method::POST, ACCOUNTS, body).await
        });
    }
    uploads
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(WAITING_CASES))]

    #[test]
    fn test_from_request_property_bodies_of_strangers_never_pile_up(
        lengths in prop::collection::vec(1..=SMALL_BODY, 1..200),
    ) {
        let test = Arc::new(TestServer::start());
        let watch = Arc::new(UploadWatch::default());

        let (most_open, waited) = build_paused_runtime()?.block_on(async {
            let started_at = Instant::now();
            let bodies = stall_bodies(&lengths, &watch);
            let uploads = begin_unsigned_uploads(&test, bodies);
            sleep(SETTLING_TIME).await;
            let most_open = watch.count_open();
            uploads.join_all().await;
            (most_open, started_at.elapsed())
        });

        let expected_count = lengths.len().min(UNSIGNED_BODIES_AT_ONCE);
        prop_assert_eq!(most_open, expected_count);
        prop_assert!(waited <= UNSIGNED_GIVING_UP_TIME, "{:?}", waited);
    }

    #[test]
    fn test_from_request_property_strangers_hold_up_no_paired_device(
        lengths in prop::collection::vec(1..=SMALL_BODY, 16..200),
        own_length in 1..MEGABYTE,
    ) {
        let trial = UploadTrial::begin()?;
        let bodies = stall_bodies(&lengths, &trial.watch);

        let waited = trial.runtime.block_on(async {
            let _uploads = begin_unsigned_uploads(&trial.test, bodies);
            sleep(SETTLING_TIME).await;
            trial.time_quick_upload(own_length).await
        });

        prop_assert!(waited < Duration::from_secs(1), "{:?}", waited);
    }

    #[test]
    fn test_from_request_property_waiting_for_a_place_ends_in_time(
        lengths in prop::collection::vec(1..=SMALL_BODY, 1..80),
    ) {
        let trial = UploadTrial::begin()?;
        let bodies = stall_bodies(&lengths, &trial.watch);

        let waited = trial.runtime.block_on(async {
            let started_at = Instant::now();
            trial.begin_helper_uploads(1, bodies).await.join_all().await;
            started_at.elapsed()
        });

        prop_assert!(waited <= GIVING_UP_TIME, "{:?}", waited);
        prop_assert_eq!(trial.watch.count_open(), 0);
    }

    #[test]
    fn test_from_request_property_only_a_fresh_request_is_read(
        age_seconds in 0..=SIGNATURE_LIFETIME_SECONDS,
        piece_count in 1..100_usize,
    ) {
        let trial = UploadTrial::begin()?;
        let length = piece_count * SMALL_BODY;
        let body =
            UploadBody::new(length, SMALL_BODY, STEADY_PAUSE, &trial.watch);
        let headers = trial.sign_as_owner(&body);
        let age = Duration::from_secs(age_seconds);
        trial.test.clock.advance(TimeDelta::from_std(age)?);

        let waited = trial.runtime.block_on(async {
            let started_at = Instant::now();
            upload_with(&trial.test, &headers, body).await;
            started_at.elapsed()
        });

        let seconds_left = SIGNATURE_LIFETIME_SECONDS - age_seconds;
        let longest_wait = Duration::from_secs(seconds_left + 1);
        prop_assert!(waited <= longest_wait, "{:?}", waited);
        prop_assert_eq!(trial.watch.count_open(), 0);
    }

    #[test]
    fn test_from_request_property_a_request_outdated_on_arrival_is_refused(
        length in 1..MEGABYTE,
        elapsed_seconds in 1..SLOW_PAUSE_SECONDS,
        excess_seconds in 1..SIGNATURE_LIFETIME_SECONDS,
    ) {
        let trial = UploadTrial::begin()?;
        let pause = Duration::from_secs(SLOW_PAUSE_SECONDS);
        let body = UploadBody::new(length, length, pause, &trial.watch);
        let headers = trial.sign_as_owner(&body);
        let step_seconds = SIGNATURE_LIFETIME_SECONDS + excess_seconds;
        let step = Duration::from_secs(step_seconds);
        let clock_step = TimeDelta::from_std(step)?;

        let response = trial.runtime.block_on(async {
            let uploading = upload_with(&trial.test, &headers, body);
            let stepping_the_clock = async {
                sleep(Duration::from_secs(elapsed_seconds)).await;
                trial.test.clock.advance(clock_step);
            };
            let (response, ()) = tokio::join!(uploading, stepping_the_clock);
            response
        });

        prop_assert_eq!(response.status, StatusCode::UNAUTHORIZED);
        prop_assert_eq!(response.error_message(), ARRIVED_TOO_LATE);
        prop_assert_eq!(trial.watch.count_begun(), 1);
    }
}
