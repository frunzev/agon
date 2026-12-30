use agon_modules::devices::{
    JoinStatus, PAIRING_SESSION_LIFETIME, PairingRequestView,
};
use axum::http::StatusCode;
use chrono::TimeDelta;
use proptest::prelude::*;

use crate::support::server_properties::fixtures::create_account;
use crate::support::server_properties::pairing_fixtures::{
    APPROVER_NONCE, JOINER_NONCE, approve_session, join_session,
    read_join_status, send_approval, send_join, start_pairing,
};
use crate::support::server_properties::started_pairing::{
    JOINING_NAME, StartedPairing, joining_registration, start_runner_pairing,
};
use crate::support::server_properties::test_client::{TestServer, block_on};

proptest! {
    #![proptest_config(ProptestConfig::with_cases(6))]

    #[test]
    fn test_approve_pairing_property_never_works_after_expiry(
        extra_seconds in 0_i64..10_000,
    ) {
        let test = TestServer::start();
        let (approve_status, join_status) = block_on(async {
            let StartedPairing {
                account,
                session,
                registration,
            } = start_runner_pairing(&test).await;
            let accepted =
                join_session(&test, &session.code, registration.clone()).await;
            test.clock.advance(
                PAIRING_SESSION_LIFETIME + TimeDelta::seconds(extra_seconds),
            );
            let response =
                send_approval(&test, &account, &session.code, &registration)
                    .await;
            let join_status =
                read_join_status(&test, accepted.join_id).await;
            (response.status, join_status)
        });

        prop_assert_eq!(approve_status, StatusCode::CONFLICT);
        prop_assert_eq!(join_status, JoinStatus::Expired);
    }

    #[test]
    fn test_join_pairing_property_never_works_after_expiry(
        extra_seconds in 0_i64..10_000,
    ) {
        let test = TestServer::start();
        let status = block_on(async {
            let account = create_account(&test).await;
            let session = start_pairing(&test, &account).await;
            test.clock.advance(
                PAIRING_SESSION_LIFETIME + TimeDelta::seconds(extra_seconds),
            );
            let registration = joining_registration();
            send_join(&test, &session.code, registration).await.status
        });

        prop_assert_eq!(status, StatusCode::CONFLICT);
    }
}

#[test]
fn pairing_codes_are_shown_in_two_groups_of_five() {
    let test = TestServer::start();
    let session = block_on(async {
        let account = create_account(&test).await;
        start_pairing(&test, &account).await
    });
    let groups: Vec<&str> = session.code.split('-').collect();

    assert_eq!(groups.len(), 2);
    assert!(groups.iter().all(|group| group.len() == 5));
    assert_eq!(session.expires_at, test.now() + PAIRING_SESSION_LIFETIME);
}

#[test]
fn joining_device_waits_then_receives_its_account() {
    let test = TestServer::start();
    let (waiting, view, approved) = block_on(async {
        let StartedPairing {
            account,
            session,
            registration,
        } = start_runner_pairing(&test).await;
        let typed_code = session.code.replace('-', " ").to_lowercase();
        let accepted =
            join_session(&test, &typed_code, registration.clone()).await;
        let waiting = read_join_status(&test, accepted.join_id).await;
        let view_path = format!("/pairing/sessions/{}", session.code);
        let view: PairingRequestView =
            test.get(&account.owner, &view_path).await.json();
        let approve_response =
            approve_session(&test, &account, &session.code, &registration)
                .await;
        assert_eq!(approve_response.status, StatusCode::OK);
        let approved = read_join_status(&test, accepted.join_id).await;
        (waiting, view, approved)
    });

    assert_eq!(
        waiting,
        JoinStatus::Waiting {
            approver_nonce: None
        }
    );
    let joining_device = view.joining.expect("the join is visible");
    assert_eq!(joining_device.name, JOINING_NAME);
    assert_eq!(joining_device.joiner_nonce, Some(JOINER_NONCE.to_vec()));
    assert_eq!(joining_device.approver_nonce, None);
    let JoinStatus::Approved {
        account,
        approver_nonce,
        ..
    } = approved
    else {
        panic!("the join is approved, not {approved:?}");
    };
    assert_eq!(approver_nonce, APPROVER_NONCE.to_vec());
    assert_eq!(account.device.name, JOINING_NAME);
    assert_eq!(account.workspaces.len(), 1);
    assert_eq!(account.sealed_workspace_keys.len(), 1);
}

#[test]
fn rejected_joins_report_rejection() {
    let test = TestServer::start();
    let status = block_on(async {
        let StartedPairing {
            account,
            session,
            registration,
        } = start_runner_pairing(&test).await;
        let accepted = join_session(&test, &session.code, registration).await;
        let reject_path = format!("/pairing/sessions/{}/reject", session.code);
        let reject_response =
            test.post_empty(&account.owner, &reject_path).await;
        assert_eq!(reject_response.status, StatusCode::NO_CONTENT);
        read_join_status(&test, accepted.join_id).await
    });

    assert_eq!(status, JoinStatus::Rejected);
}
