use agon_modules::devices::{
    Device, DeviceRole, PAIRING_SESSIONS, PairingRequestView,
};
use axum::http::StatusCode;
use proptest::prelude::*;

use crate::support::server_properties::fixtures::{
    Account, create_account, identity_from_seed, registration_for,
};
use crate::support::server_properties::helper_device::pair_helper;
use crate::support::server_properties::pairing_fixtures::{
    approve_session, join_session, read_join_status, send_approval, send_join,
    start_pairing,
};
use crate::support::server_properties::saved_state::{
    read_state, restart_after_change,
};
use crate::support::server_properties::started_pairing::{
    JOINING_NAME, JOINING_SEED, join_started_pairing, joining_registration,
    start_runner_pairing,
};
use crate::support::server_properties::test_client::{
    TestResponse, TestServer, block_on,
};

const REFUSAL_CASES: u32 = 6;
const LATE_JOINING_SEEDS: std::ops::Range<u8> = 10..200;
const MALFORMED_CODE_PATTERN: &str = "[!@#$%&*]{1,12}";

async fn count_devices(test: &TestServer, account: &Account) -> usize {
    let devices: Vec<Device> =
        test.get(&account.owner, "/devices").await.json();
    devices.len()
}

fn check_conflict_pairs_no_device<SendRequest>(
    expected_message: &str,
    send_request: SendRequest,
) -> Result<(), TestCaseError>
where
    SendRequest: AsyncFnOnce(&TestServer, &Account, &str) -> TestResponse,
{
    let test = TestServer::start();
    let (response, device_count) = block_on(async {
        let account = create_account(&test).await;
        let session = start_pairing(&test, &account).await;
        let response = send_request(&test, &account, &session.code).await;
        (response, count_devices(&test, &account).await)
    });

    prop_assert_eq!(response.status, StatusCode::CONFLICT);
    prop_assert_eq!(response.error_message(), expected_message);
    prop_assert_eq!(device_count, 1);
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(REFUSAL_CASES))]

    #[test]
    fn test_join_pairing_property_a_paired_device_never_joins_again(
        name in "[a-z][a-z0-9-]{0,20}",
    ) {
        let join_again = async |test: &TestServer,
                                account: &Account,
                                code: &str| {
            let registration =
                registration_for(&account.owner, &name, DeviceRole::Client);
            send_join(test, code, registration).await
        };

        check_conflict_pairs_no_device(
            "this device is already paired",
            join_again,
        )?;
    }

    #[test]
    fn test_join_pairing_property_a_malformed_code_is_named_malformed(
        code in MALFORMED_CODE_PATTERN,
    ) {
        let test = TestServer::start();
        let response = block_on(async {
            start_runner_pairing(&test).await;
            send_join(&test, &code, joining_registration()).await
        });

        prop_assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
        prop_assert_eq!(
            response.error_message(),
            "the pairing code is malformed"
        );
    }

    #[test]
    fn test_join_pairing_property_one_code_admits_one_device(
        late_seed in LATE_JOINING_SEEDS,
    ) {
        let test = TestServer::start();
        let (late_join, approved) = block_on(async {
            let started = start_runner_pairing(&test).await;
            let code = &started.session.code;
            let registration = started.registration.clone();
            join_session(&test, code, registration.clone()).await;
            let late_device = identity_from_seed(late_seed);
            let late_registration =
                registration_for(&late_device, "late", DeviceRole::Runner);
            let late_join = send_join(&test, code, late_registration).await;
            let approved =
                approve_session(&test, &started.account, code, &registration)
                    .await;
            (late_join, approved)
        });

        prop_assert_eq!(late_join.status, StatusCode::CONFLICT);
        prop_assert_eq!(
            late_join.error_message(),
            "another device already joined with this code"
        );
        prop_assert_eq!(approved.status, StatusCode::OK);
        prop_assert_eq!(approved.json::<Device>().name, JOINING_NAME);
    }

    #[test]
    fn test_show_pairing_request_property_only_who_showed_the_code_sees_it(
        is_helper_showing in any::<bool>(),
        has_joined in any::<bool>(),
    ) {
        let test = TestServer::start();
        let (by_shower, by_other) = block_on(async {
            let account = create_account(&test).await;
            let helper = pair_helper(&test, &account).await;
            let (shower, other) = if is_helper_showing {
                (&helper, &account)
            } else {
                (&account, &helper)
            };
            let code = start_pairing(&test, shower).await.code;
            if has_joined {
                join_session(&test, &code, joining_registration()).await;
            }
            let path = format!("{PAIRING_SESSIONS}/{code}");
            let by_shower = test.get(&shower.owner, &path).await;
            let by_other = test.get(&other.owner, &path).await;
            (by_shower, by_other)
        });

        prop_assert_eq!(by_other.status, StatusCode::FORBIDDEN);
        prop_assert_eq!(by_shower.status, StatusCode::OK);
        let shown: PairingRequestView = by_shower.json();
        prop_assert_eq!(shown.joining.is_some(), has_joined);
    }

    #[test]
    fn test_approve_pairing_property_nothing_is_approved_before_a_join(
        seed in LATE_JOINING_SEEDS,
    ) {
        let registration = registration_for(
            &identity_from_seed(seed),
            JOINING_NAME,
            DeviceRole::Runner,
        );
        let approve_early = async |test: &TestServer,
                                   account: &Account,
                                   code: &str| {
            send_approval(test, account, code, &registration).await
        };

        check_conflict_pairs_no_device(
            "no device has joined yet",
            approve_early,
        )?;
    }

    #[test]
    fn test_approve_pairing_property_two_codes_pair_a_device_once(
        approves_last_code_first in any::<bool>(),
    ) {
        let test = TestServer::start();
        let (first, second, device_count) = block_on(async {
            let account = create_account(&test).await;
            let helper = pair_helper(&test, &account).await;
            let registration = joining_registration();
            let mut pairings = Vec::new();
            for approver in [&account, &helper] {
                let session = start_pairing(&test, approver).await;
                join_session(&test, &session.code, registration.clone()).await;
                pairings.push((approver, session.code));
            }
            if approves_last_code_first {
                pairings.reverse();
            }
            let (approver, code) = &pairings[0];
            let first =
                approve_session(&test, approver, code, &registration).await;
            let (approver, code) = &pairings[1];
            let second =
                send_approval(&test, approver, code, &registration).await;
            (first, second, count_devices(&test, &account).await)
        });

        prop_assert_eq!(first.status, StatusCode::OK);
        prop_assert_eq!(second.status, StatusCode::NOT_FOUND);
        prop_assert_eq!(
            second.error_message(),
            "the pairing session was not found"
        );
        prop_assert_eq!(device_count, 3);
    }

    #[test]
    fn test_approve_pairing_property_a_paired_device_is_never_replaced(
        name in "[a-z][a-z0-9-]{0,20}",
    ) {
        let test = TestServer::start();
        let (started, _accepted) = join_started_pairing(&test);
        let owner_id = started.account.owner.device_id();
        let joining_id = identity_from_seed(JOINING_SEED).device_id();
        let restarted = restart_after_change(&test, |state| {
            let paired_meanwhile = Device {
                id: joining_id.clone(),
                name,
                ..state.devices[&owner_id].clone()
            };
            state.devices.insert(joining_id, paired_meanwhile);
        });
        let before = read_state(&restarted);

        let response = block_on(send_approval(
            &restarted,
            &started.account,
            &started.session.code,
            &started.registration,
        ));

        prop_assert_eq!(response.status, StatusCode::CONFLICT);
        prop_assert_eq!(
            response.error_message(),
            "this device is already paired"
        );
        prop_assert_eq!(read_state(&restarted), before);
    }

    #[test]
    fn test_show_join_status_property_a_join_approved_without_a_nonce_fails(
        extra_reads in 0_usize..3,
    ) {
        let test = TestServer::start();
        let join_id = block_on(async {
            let started = start_runner_pairing(&test).await;
            let code = &started.session.code;
            let registration = started.registration.clone();
            let accepted =
                join_session(&test, code, registration.clone()).await;
            approve_session(&test, &started.account, code, &registration)
                .await;
            read_join_status(&test, accepted.join_id).await;
            accepted.join_id
        });
        let restarted = restart_after_change(&test, |state| {
            for join in state.joins.values_mut() {
                join.approver_nonce = None;
            }
        });

        for _read in 0..=extra_reads {
            let path = format!("/pairing/join/{join_id}");
            let response = block_on(restarted.send_unsigned(
                axum::http::Method::GET,
                &path,
                Vec::new(),
            ));

            prop_assert_eq!(
                response.status,
                StatusCode::INTERNAL_SERVER_ERROR
            );
            prop_assert_eq!(
                response.error_message(),
                "the approved join has no nonce"
            );
        }
    }
}
