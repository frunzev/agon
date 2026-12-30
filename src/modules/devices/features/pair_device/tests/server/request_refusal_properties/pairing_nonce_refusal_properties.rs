use agon_modules::devices::{
    JoinAccepted, JoinStatus, PAIRING_COMMITMENT_LENGTH, PAIRING_NONCE_LENGTH,
    PAIRING_SESSION_LIFETIME, PairingCommitment, PairingRequestView,
};
use axum::http::StatusCode;
use chrono::TimeDelta;
use proptest::prelude::*;
use uuid::Uuid;

use crate::support::server_properties::pairing_fixtures::{
    APPROVER_NONCE, commitment_for, commitment_path, read_join_status,
    reveal_approver_nonce, send_join, send_joiner_nonce,
};
use crate::support::server_properties::started_pairing::{
    StartedPairing, start_runner_pairing,
};
use crate::support::server_properties::test_client::{
    TestResponse, TestServer, block_on,
};

const REFUSAL_CASES: u32 = 6;
const MOST_EXTRA_SECONDS: i64 = 10_000;

fn nonce_of(fill: u8) -> Vec<u8> {
    vec![fill; PAIRING_NONCE_LENGTH]
}

async fn join_without_nonce(
    test: &TestServer,
    started: &StartedPairing,
) -> Uuid {
    let registration = started.registration.clone();
    let joined = send_join(test, &started.session.code, registration).await;
    assert_eq!(joined.status, StatusCode::CREATED, "{joined:?}");
    let accepted: JoinAccepted = joined.json();
    accepted.join_id
}

fn send_nonce_after_join_ended(
    nonce_fill: u8,
    end_join: impl AsyncFnOnce(&TestServer, &StartedPairing),
) -> (TestResponse, JoinStatus) {
    let test = TestServer::start();
    block_on(async {
        let started = start_runner_pairing(&test).await;
        let join_id = join_without_nonce(&test, &started).await;
        end_join(&test, &started).await;
        let nonce = nonce_of(nonce_fill);
        let response = send_joiner_nonce(&test, join_id, &nonce).await;
        (response, read_join_status(&test, join_id).await)
    })
}

fn check_conflict(
    response: &TestResponse,
    message: &str,
) -> Result<(), TestCaseError> {
    prop_assert_eq!(response.status, StatusCode::CONFLICT);
    prop_assert_eq!(response.error_message(), message);
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(REFUSAL_CASES))]

    #[test]
    fn test_commit_pairing_property_the_first_commitment_stays(
        later_fill in any::<u8>(),
    ) {
        let test = TestServer::start();
        let (response, accepted, first_commitment) = block_on(async {
            let started = start_runner_pairing(&test).await;
            let code = &started.session.code;
            let later = PairingCommitment {
                commitment: vec![later_fill; PAIRING_COMMITMENT_LENGTH],
            };
            let owner = &started.account.owner;
            let response =
                test.post(owner, &commitment_path(code), &later).await;
            let first =
                commitment_for(&started.account, code, &APPROVER_NONCE);
            let joined = send_join(&test, code, started.registration).await;
            let accepted: JoinAccepted = joined.json();
            (response, accepted, first.commitment)
        });

        let refusal = "the pairing code already has a commitment";
        check_conflict(&response, refusal)?;
        prop_assert_eq!(accepted.approver_commitment, first_commitment);
    }

    #[test]
    fn test_reveal_approver_nonce_property_waits_for_a_joining_device(
        nonce_fill in any::<u8>(),
    ) {
        let test = TestServer::start();
        let response = block_on(async {
            let started = start_runner_pairing(&test).await;
            let code = &started.session.code;
            let nonce = nonce_of(nonce_fill);
            reveal_approver_nonce(&test, &started.account, code, &nonce).await
        });

        check_conflict(&response, "no device has joined yet")?;
    }

    #[test]
    fn test_receive_joiner_nonce_property_a_rejected_join_stays_rejected(
        nonce_fill in any::<u8>(),
    ) {
        let reject = async |test: &TestServer, started: &StartedPairing| {
            let code = &started.session.code;
            let reject_path = format!("/pairing/sessions/{code}/reject");
            let owner = &started.account.owner;
            let rejected = test.post_empty(owner, &reject_path).await;
            assert_eq!(rejected.status, StatusCode::NO_CONTENT);
        };

        let (response, status) =
            send_nonce_after_join_ended(nonce_fill, reject);

        check_conflict(&response, "the join request is already decided")?;
        prop_assert_eq!(status, JoinStatus::Rejected);
    }

    #[test]
    fn test_receive_joiner_nonce_property_an_expired_join_takes_no_nonce(
        nonce_fill in any::<u8>(),
        extra_seconds in 0..MOST_EXTRA_SECONDS,
    ) {
        let expire = async |test: &TestServer, _started: &StartedPairing| {
            let extra_time = TimeDelta::seconds(extra_seconds);
            test.clock.advance(PAIRING_SESSION_LIFETIME + extra_time);
        };

        let (response, status) =
            send_nonce_after_join_ended(nonce_fill, expire);

        check_conflict(&response, "the pairing session has expired")?;
        prop_assert_eq!(status, JoinStatus::Expired);
    }

    #[test]
    fn test_receive_joiner_nonce_property_the_first_nonce_stays(
        first_fill in any::<u8>(),
        later_fill in any::<u8>(),
    ) {
        let test = TestServer::start();
        let (response, view) = block_on(async {
            let started = start_runner_pairing(&test).await;
            let join_id = join_without_nonce(&test, &started).await;
            let first = nonce_of(first_fill);
            let taken = send_joiner_nonce(&test, join_id, &first).await;
            assert_eq!(taken.status, StatusCode::NO_CONTENT);
            let later = nonce_of(later_fill);
            let response = send_joiner_nonce(&test, join_id, &later).await;
            let path = format!("/pairing/sessions/{}", started.session.code);
            let view: PairingRequestView =
                test.get(&started.account.owner, &path).await.json();
            (response, view)
        });

        check_conflict(
            &response,
            "the joining device already sent its nonce",
        )?;
        let joining = view.joining.expect("the join is visible");
        prop_assert_eq!(joining.joiner_nonce, Some(nonce_of(first_fill)));
    }
}
