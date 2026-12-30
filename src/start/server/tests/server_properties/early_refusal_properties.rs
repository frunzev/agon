use std::time::Duration;

use agon_modules::devices::DeviceRole;
use agon_shared::encryption::RequestHeaderValues;
use axum::http::StatusCode;
use chrono::TimeDelta;
use proptest::prelude::*;
use tokio::time::{sleep, timeout};

use crate::support::server_properties::fixtures::{
    identity_from_seed, pair_device,
};
use crate::support::server_properties::requeue_fixtures::revoke_runner;
use crate::support::server_properties::upload_body::UploadBody;
use crate::support::server_properties::upload_steps::{
    HELPER_SEED, MEGABYTE, SMALL_BODY, UploadTrial, pair_helpers, sign_upload,
    upload, upload_with,
};

const REFUSAL_CASES: u32 = 8;
const SIGNATURE_LIFETIME: TimeDelta = TimeDelta::minutes(5);
const ARRIVAL_TIME: Duration = Duration::from_secs(20);

#[derive(Clone, Copy, Debug)]
enum Forgery {
    Name,
    Nonce,
    BodyHash,
    Time,
    Signature,
}

fn any_forgery() -> impl Strategy<Value = Forgery> {
    prop_oneof![
        Just(Forgery::Name),
        Just(Forgery::Nonce),
        Just(Forgery::BodyHash),
        Just(Forgery::Time),
        Just(Forgery::Signature),
    ]
}

fn mix_headers(
    own: RequestHeaderValues,
    foreign: RequestHeaderValues,
    forgery: Forgery,
) -> RequestHeaderValues {
    match forgery {
        Forgery::Name => RequestHeaderValues {
            device_id: foreign.device_id,
            ..own
        },
        Forgery::Nonce => RequestHeaderValues {
            nonce: foreign.nonce,
            ..own
        },
        Forgery::BodyHash => RequestHeaderValues {
            body_hash: foreign.body_hash,
            ..own
        },
        Forgery::Time => RequestHeaderValues {
            timestamp: foreign.timestamp,
            ..own
        },
        Forgery::Signature => RequestHeaderValues {
            signature: foreign.signature,
            ..own
        },
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(REFUSAL_CASES))]

    #[test]
    fn test_from_request_property_nothing_of_an_untrusted_device_is_read(
        length in 1..8 * MEGABYTE,
        was_paired in any::<bool>(),
    ) {
        let trial = UploadTrial::begin()?;
        let stranger = identity_from_seed(HELPER_SEED);
        let body = UploadBody::arriving_at_once(length, &trial.watch);

        let response = trial.runtime.block_on(async {
            if was_paired {
                pair_device(
                    &trial.test,
                    &trial.account,
                    &stranger,
                    "old-laptop",
                    DeviceRole::Client,
                )
                .await;
                revoke_runner(&trial.test, &trial.account, &stranger).await;
            }
            upload(&trial.test, &stranger, body).await
        });

        let expected_status = if was_paired {
            StatusCode::FORBIDDEN
        } else {
            StatusCode::UNAUTHORIZED
        };
        prop_assert_eq!(response.status, expected_status);
        prop_assert_eq!(trial.watch.count_begun(), 0);
    }

    #[test]
    fn test_from_request_property_nothing_of_a_forged_request_is_read(
        length in 1..8 * MEGABYTE,
        forgery in any_forgery(),
        other_length in 1..SMALL_BODY,
        later_seconds in 1_i64..200,
    ) {
        prop_assume!(length != other_length);
        let trial = UploadTrial::begin()?;
        let helper = identity_from_seed(HELPER_SEED);
        let body = UploadBody::arriving_at_once(length, &trial.watch);
        let other_body =
            UploadBody::arriving_at_once(other_length, &trial.watch);

        let response = trial.runtime.block_on(async {
            pair_helpers(&trial.test, &trial.account, 1).await;
            let own = sign_upload(&trial.test, &helper, &body);
            trial.test.clock.advance(TimeDelta::seconds(later_seconds));
            let foreign = trial.sign_as_owner(&other_body);
            let forged = mix_headers(own, foreign, forgery);
            upload_with(&trial.test, &forged, body).await
        });

        prop_assert_eq!(response.status, StatusCode::UNAUTHORIZED);
        prop_assert_eq!(trial.watch.count_begun(), 0);
    }

    #[test]
    fn test_from_request_property_nothing_of_an_old_request_is_read(
        length in 1..8 * MEGABYTE,
        excess_seconds in 1_i64..100_000,
    ) {
        let trial = UploadTrial::begin()?;
        let body = UploadBody::arriving_at_once(length, &trial.watch);
        let headers = trial.sign_as_owner(&body);
        let excess = TimeDelta::seconds(excess_seconds);
        trial.test.clock.advance(SIGNATURE_LIFETIME + excess);

        let uploading = upload_with(&trial.test, &headers, body);
        let response = trial.runtime.block_on(uploading);

        prop_assert_eq!(response.status, StatusCode::UNAUTHORIZED);
        prop_assert_eq!(trial.watch.count_begun(), 0);
    }

    #[test]
    fn test_from_request_property_only_the_signed_body_is_taken(
        signed_length in 1..MEGABYTE,
        sent_length in 1..MEGABYTE,
    ) {
        prop_assume!(signed_length != sent_length);
        let trial = UploadTrial::begin()?;
        let signed_body =
            UploadBody::arriving_at_once(signed_length, &trial.watch);
        let sent_body =
            UploadBody::arriving_at_once(sent_length, &trial.watch);
        let headers = trial.sign_as_owner(&signed_body);

        let uploading = upload_with(&trial.test, &headers, sent_body);
        let response = trial.runtime.block_on(uploading);

        prop_assert_eq!(response.status, StatusCode::UNAUTHORIZED);
        prop_assert_eq!(trial.watch.count_begun(), 1);
    }

    #[test]
    fn test_from_request_property_a_copied_request_counts_only_once(
        length in prop_oneof![2..=SMALL_BODY, SMALL_BODY + 1..MEGABYTE],
        later_seconds in 0_i64..2_000,
    ) {
        let trial = UploadTrial::begin()?;
        let make_body =
            |pause| UploadBody::new(length, length, pause, &trial.watch);
        let headers = trial.sign_as_owner(&make_body(ARRIVAL_TIME));

        let (copy, own) = trial.runtime.block_on(async {
            let copied_body = make_body(ARRIVAL_TIME);
            let copying = upload_with(&trial.test, &headers, copied_body);
            let sending = async {
                let own_body = make_body(Duration::ZERO);
                let own = upload_with(&trial.test, &headers, own_body).await;
                trial.test.clock.advance(TimeDelta::seconds(later_seconds));
                trial.upload_as_owner(make_body(Duration::ZERO)).await;
                own
            };
            tokio::join!(copying, sending)
        });

        let refused_count = [copy, own]
            .iter()
            .filter(|answer| answer.status == StatusCode::UNAUTHORIZED)
            .count();
        prop_assert_eq!(refused_count, 1);
    }

    #[test]
    fn test_from_request_property_a_broken_off_request_may_be_sent_again(
        length in 2..MEGABYTE,
        broken_off_after_seconds in 0_u64..10,
    ) {
        let trial = UploadTrial::begin()?;
        let slow_body =
            UploadBody::new(length, length, ARRIVAL_TIME, &trial.watch);
        let next_body = UploadBody::arriving_at_once(length, &trial.watch);
        let headers = trial.sign_as_owner(&slow_body);
        let patience = Duration::from_secs(broken_off_after_seconds);

        let (is_broken_off, later) = trial.runtime.block_on(async {
            let sending = upload_with(&trial.test, &headers, slow_body);
            let is_broken_off = timeout(patience, sending).await.is_err();
            let later = upload_with(&trial.test, &headers, next_body).await;
            (is_broken_off, later)
        });

        prop_assert!(is_broken_off);
        prop_assert_ne!(later.status, StatusCode::UNAUTHORIZED);
    }

    #[test]
    fn test_from_request_property_a_removal_during_an_upload_counts(
        length in 2..MEGABYTE,
        removed_after_seconds in 1_u64..20,
    ) {
        let trial = UploadTrial::begin()?;
        let helper = identity_from_seed(HELPER_SEED);
        let body =
            UploadBody::new(length, length, ARRIVAL_TIME, &trial.watch);

        let answered = trial.runtime.block_on(async {
            let mut uploads =
                trial.begin_helper_uploads(1, vec![body]).await;
            sleep(Duration::from_secs(removed_after_seconds)).await;
            revoke_runner(&trial.test, &trial.account, &helper).await;
            uploads.join_next().await
        });

        let is_refused = matches!(
            &answered,
            Some(Ok(response)) if response.status == StatusCode::FORBIDDEN,
        );
        prop_assert!(is_refused, "{answered:?}");
        prop_assert_eq!(trial.watch.count_begun(), 1);
    }
}
