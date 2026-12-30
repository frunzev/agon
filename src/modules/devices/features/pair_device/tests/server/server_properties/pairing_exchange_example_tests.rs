use axum::http::StatusCode;

use crate::pair_device::server::server_properties::pairing_exchange_tests::waiting_with;
use crate::support::server_properties::fixtures::create_account;
use crate::support::server_properties::pairing_fixtures::{
    APPROVER_NONCE, approval_for, approve_path, join_session, open_session,
    read_join_status, reveal_approver_nonce, send_join, start_pairing,
};
use crate::support::server_properties::started_pairing::{
    StartedPairing, join_and_reveal, joining_registration,
    start_runner_pairing,
};
use crate::support::server_properties::test_client::{TestServer, block_on};

#[test]
fn joining_a_code_without_a_commitment_is_refused() {
    let test = TestServer::start();
    let status = block_on(async {
        let account = create_account(&test).await;
        let session = open_session(&test, &account).await;
        let registration = joining_registration();
        send_join(&test, &session.code, registration).await.status
    });

    assert_eq!(status, StatusCode::CONFLICT);
}

#[test]
fn the_approver_reveals_only_after_the_joiner_nonce() {
    let test = TestServer::start();
    let (early_status, approve_status) = block_on(async {
        let StartedPairing {
            account,
            session,
            registration,
        } = start_runner_pairing(&test).await;
        send_join(&test, &session.code, registration.clone()).await;
        let early = reveal_approver_nonce(
            &test,
            &account,
            &session.code,
            &APPROVER_NONCE,
        )
        .await;
        let approval = approval_for(&account, &session.code, &registration);
        let approved = test
            .post(&account.owner, &approve_path(&session.code), &approval)
            .await;
        (early.status, approved.status)
    });

    assert_eq!(early_status, StatusCode::CONFLICT);
    assert_eq!(approve_status, StatusCode::CONFLICT);
}

#[test]
fn an_approval_from_an_earlier_attempt_is_refused() {
    let test = TestServer::start();
    let status = block_on(async {
        let account = create_account(&test).await;
        let registration = joining_registration();
        let earlier = start_pairing(&test, &account).await;
        let old_approval =
            approval_for(&account, &earlier.code, &registration);
        let session = start_pairing(&test, &account).await;
        join_and_reveal(&test, &account, &session.code, registration).await;
        test.post(&account.owner, &approve_path(&session.code), &old_approval)
            .await
            .status
    });

    assert_eq!(status, StatusCode::CONFLICT);
}

#[test]
fn the_join_status_relays_the_revealed_approver_nonce() {
    let test = TestServer::start();
    let (before, after) = block_on(async {
        let StartedPairing {
            account,
            session,
            registration,
        } = start_runner_pairing(&test).await;
        let accepted = join_session(&test, &session.code, registration).await;
        let before = read_join_status(&test, accepted.join_id).await;
        reveal_approver_nonce(&test, &account, &session.code, &APPROVER_NONCE)
            .await;
        let after = read_join_status(&test, accepted.join_id).await;
        (before, after)
    });

    assert_eq!(before, waiting_with(None));
    assert_eq!(after, waiting_with(Some(APPROVER_NONCE.to_vec())));
}
