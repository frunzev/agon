use agon_modules::devices::{
    JoinStatus, PAIRING_COMMITMENT_LENGTH, PAIRING_NONCE_LENGTH,
    PairingCommitment,
};
use axum::http::StatusCode;
use proptest::collection::vec;
use proptest::prelude::*;

use crate::support::server_properties::fixtures::create_account;
use crate::support::server_properties::pairing_fixtures::{
    APPROVER_NONCE, JOINER_NONCE, approval_for, approve_path, commitment_for,
    commitment_path, join_session, open_session, read_join_status,
    reveal_approver_nonce, send_join, send_joiner_nonce,
};
use crate::support::server_properties::started_pairing::{
    StartedPairing, join_and_reveal, start_runner_pairing,
};
use crate::support::server_properties::test_client::{TestServer, block_on};

const EXCHANGE_CASES: u32 = 6;
const LONGEST_FUZZ_SIGNATURE: usize = 96;

pub fn waiting_with(approver_nonce: Option<Vec<u8>>) -> JoinStatus {
    JoinStatus::Waiting { approver_nonce }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(EXCHANGE_CASES))]

    #[test]
    fn test_commit_pairing_property_takes_one_commitment_of_its_length(
        commitment_length in 0_usize..=(2 * PAIRING_COMMITMENT_LENGTH),
    ) {
        let test = TestServer::start();
        let (first_status, second_status) = block_on(async {
            let account = create_account(&test).await;
            let session = open_session(&test, &account).await;
            let path = commitment_path(&session.code);
            let first = PairingCommitment {
                commitment: vec![APPROVER_NONCE[0]; commitment_length],
            };
            let first_response =
                test.post(&account.owner, &path, &first).await;
            let second =
                commitment_for(&account, &session.code, &APPROVER_NONCE);
            let second_response =
                test.post(&account.owner, &path, &second).await;
            (first_response.status, second_response.status)
        });

        if commitment_length == PAIRING_COMMITMENT_LENGTH {
            prop_assert_eq!(first_status, StatusCode::NO_CONTENT);
            prop_assert_eq!(second_status, StatusCode::CONFLICT);
        } else {
            prop_assert_eq!(first_status, StatusCode::UNPROCESSABLE_ENTITY);
            prop_assert_eq!(second_status, StatusCode::NO_CONTENT);
        }
    }

    #[test]
    fn test_approve_pairing_property_refuses_a_fuzzed_signature(
        fuzzed_signature in vec(any::<u8>(), 0..LONGEST_FUZZ_SIGNATURE),
    ) {
        let test = TestServer::start();
        let status = block_on(async {
            let StartedPairing {
                account,
                session,
                registration,
            } = start_runner_pairing(&test).await;
            join_and_reveal(
                &test,
                &account,
                &session.code,
                registration.clone(),
            )
            .await;
            let mut approval =
                approval_for(&account, &session.code, &registration);
            approval.approval_signature = fuzzed_signature;
            test.post(&account.owner, &approve_path(&session.code), &approval)
                .await
                .status
        });

        prop_assert_eq!(status, StatusCode::CONFLICT);
    }

    #[test]
    fn test_reveal_approver_nonce_property_refuses_a_replayed_nonce(
        replayed_nonce in vec(any::<u8>(), PAIRING_NONCE_LENGTH),
    ) {
        prop_assume!(replayed_nonce != APPROVER_NONCE.to_vec());
        let test = TestServer::start();
        let (status, join_status) = block_on(async {
            let StartedPairing {
                account,
                session,
                registration,
            } = start_runner_pairing(&test).await;
            let accepted =
                join_session(&test, &session.code, registration).await;
            let revealed = reveal_approver_nonce(
                &test,
                &account,
                &session.code,
                &replayed_nonce,
            )
            .await;
            let join_status = read_join_status(&test, accepted.join_id).await;
            (revealed.status, join_status)
        });

        prop_assert_eq!(status, StatusCode::CONFLICT);
        prop_assert_eq!(join_status, waiting_with(None));
    }

    #[test]
    fn test_send_joiner_nonce_property_takes_one_nonce_of_nonce_length(
        nonce_length in 0_usize..=(2 * PAIRING_NONCE_LENGTH),
    ) {
        let test = TestServer::start();
        let (first_status, second_status) = block_on(async {
            let StartedPairing {
                session,
                registration,
                ..
            } = start_runner_pairing(&test).await;
            let joined = send_join(&test, &session.code, registration).await;
            let join_id = joined.json::<
                agon_modules::devices::JoinAccepted,
            >()
            .join_id;
            let nonce = vec![JOINER_NONCE[0]; nonce_length];
            let first = send_joiner_nonce(&test, join_id, &nonce).await;
            let second =
                send_joiner_nonce(&test, join_id, &JOINER_NONCE).await;
            (first.status, second.status)
        });

        if nonce_length == PAIRING_NONCE_LENGTH {
            prop_assert_eq!(first_status, StatusCode::NO_CONTENT);
            prop_assert_eq!(second_status, StatusCode::CONFLICT);
        } else {
            prop_assert_eq!(first_status, StatusCode::UNPROCESSABLE_ENTITY);
            prop_assert_eq!(second_status, StatusCode::NO_CONTENT);
        }
    }
}
