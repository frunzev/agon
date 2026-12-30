use std::time::Duration;

use axum::http::StatusCode;
use proptest::prelude::*;
use tokio::time::{sleep, timeout};

use crate::support::server_properties::upload_body::UploadBody;
use crate::support::server_properties::upload_steps::{
    MEGABYTE, SETTLING_TIME, SMALL_BODY, UploadTrial, stall_bodies,
};

const BODY_CASES: u32 = 8;
const SLOWEST_BYTES_PER_SECOND: usize = 16 * 1024;
const LARGE_BODIES_AT_ONCE: usize = 4;
const GIVING_UP_TIME: Duration = Duration::from_secs(61);
const HELPERS_FOR_EVERY_PLACE: u8 = 4;
const SMALL_BODIES_PER_DEVICE: usize = 16;
const UNDERSTOOD_AS_JSON: &str = "the request body is invalid";

proptest! {
    #![proptest_config(ProptestConfig::with_cases(BODY_CASES))]

    #[test]
    fn test_from_request_property_a_trickling_body_is_given_up_in_time(
        length in 1..2 * MEGABYTE,
        piece_length in 1..SMALL_BODY,
        pause_seconds in 1_u64..200,
    ) {
        let trial = UploadTrial::begin()?;
        let pause = Duration::from_secs(pause_seconds);
        let body = UploadBody::new(length, piece_length, pause, &trial.watch);

        let waited = trial.runtime.block_on(trial.time_owner_upload(body));

        let whole_seconds = u64::try_from(length / SLOWEST_BYTES_PER_SECOND)?;
        let longest_wait = GIVING_UP_TIME + Duration::from_secs(whole_seconds);
        prop_assert!(waited <= longest_wait, "{:?}", waited);
        prop_assert_eq!(trial.watch.count_open(), 0);
    }

    #[test]
    fn test_from_request_property_large_bodies_never_pile_up(
        lengths in prop::collection::vec(
            SMALL_BODY + 1..MEGABYTE,
            1..4 * LARGE_BODIES_AT_ONCE,
        ),
        helper_count in 1..8_u8,
    ) {
        let trial = UploadTrial::begin()?;
        let bodies = stall_bodies(&lengths, &trial.watch);

        let most_open = trial.runtime.block_on(async {
            let mut uploads =
                trial.begin_helper_uploads(helper_count, bodies).await;
            let mut most_open = 0;
            while !uploads.is_empty() {
                let ended = timeout(SETTLING_TIME, uploads.join_next()).await;
                most_open = most_open.max(trial.watch.count_open());
                if ended.is_err() {
                    sleep(Duration::from_secs(1)).await;
                }
            }
            most_open
        });

        let sender_count = lengths.len().min(usize::from(helper_count));
        prop_assert_eq!(most_open, sender_count.min(LARGE_BODIES_AT_ONCE));
    }

    #[test]
    fn test_from_request_property_one_device_holds_up_no_other(
        lengths in prop::collection::vec(
            SMALL_BODY + 1..MEGABYTE,
            1..4 * LARGE_BODIES_AT_ONCE,
        ),
        other_length in SMALL_BODY + 1..MEGABYTE,
    ) {
        let trial = UploadTrial::begin()?;
        let bodies = stall_bodies(&lengths, &trial.watch);

        let waited = trial.runtime.block_on(async {
            let _uploads = trial.begin_helper_uploads(1, bodies).await;
            trial.time_quick_upload(other_length).await
        });

        prop_assert!(waited < Duration::from_secs(1), "{:?}", waited);
    }

    #[test]
    fn test_from_request_property_large_bodies_hold_up_no_small_request(
        lengths in prop::collection::vec(
            SMALL_BODY + 1..MEGABYTE,
            LARGE_BODIES_AT_ONCE..4 * LARGE_BODIES_AT_ONCE,
        ),
        small_lengths in prop::collection::vec(0..=SMALL_BODY, 1..10),
    ) {
        let trial = UploadTrial::begin()?;
        let bodies = stall_bodies(&lengths, &trial.watch);

        let waited = trial.runtime.block_on(async {
            let _uploads = trial
                .begin_helper_uploads(HELPERS_FOR_EVERY_PLACE, bodies)
                .await;
            let mut waited = Duration::ZERO;
            for length in small_lengths {
                waited += trial.time_quick_upload(length).await;
            }
            waited
        });

        prop_assert!(waited < Duration::from_secs(1), "{:?}", waited);
    }

    #[test]
    fn test_from_request_property_an_endless_body_is_refused_unread(
        excess_length in 1..MEGABYTE,
    ) {
        let trial = UploadTrial::begin()?;
        let length = 16 * MEGABYTE + excess_length;
        let body = UploadBody::arriving_at_once(length, &trial.watch);

        let response = trial.runtime.block_on(trial.upload_as_owner(body));

        prop_assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
        prop_assert_eq!(trial.watch.count_begun(), 0);
    }

    #[test]
    fn test_from_request_property_a_body_of_unknown_length_counts_as_large(
        lengths in prop::collection::vec(
            1..SMALL_BODY,
            2 * LARGE_BODIES_AT_ONCE,
        ),
    ) {
        let trial = UploadTrial::begin()?;
        let mut bodies = Vec::new();
        for body in stall_bodies(&lengths, &trial.watch) {
            bodies.push(body.hide_length());
        }

        let most_open = trial.runtime.block_on(async {
            let helper_count = HELPERS_FOR_EVERY_PLACE + 2;
            let _uploads =
                trial.begin_helper_uploads(helper_count, bodies).await;
            trial.watch.count_open()
        });

        prop_assert_eq!(most_open, LARGE_BODIES_AT_ONCE);
    }

    #[test]
    fn test_from_request_property_a_slow_but_steady_body_arrives_whole(
        piece_count in 1..64_usize,
        pause_seconds in 1_u64..=4,
    ) {
        let trial = UploadTrial::begin()?;
        let length = piece_count * SMALL_BODY;
        let pause = Duration::from_secs(pause_seconds);
        let body = UploadBody::new(length, SMALL_BODY, pause, &trial.watch);

        let response = trial.runtime.block_on(trial.upload_as_owner(body));

        let is_read_to_the_end =
            response.error_message().starts_with(UNDERSTOOD_AS_JSON);
        prop_assert!(is_read_to_the_end, "{response:?}");
    }

    #[test]
    fn test_from_request_property_small_bodies_of_one_device_never_pile_up(
        lengths in prop::collection::vec(1..=SMALL_BODY, 1..80),
        other_length in 1..=SMALL_BODY,
    ) {
        let trial = UploadTrial::begin()?;
        let bodies = stall_bodies(&lengths, &trial.watch);

        let (most_open, waited) = trial.runtime.block_on(async {
            let _uploads = trial.begin_helper_uploads(1, bodies).await;
            let most_open = trial.watch.count_open();
            (most_open, trial.time_quick_upload(other_length).await)
        });

        let expected_count = lengths.len().min(SMALL_BODIES_PER_DEVICE);
        prop_assert_eq!(most_open, expected_count);
        prop_assert!(waited < Duration::from_secs(1), "{:?}", waited);
    }
}
