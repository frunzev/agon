use axum::http::StatusCode;
use chrono::TimeDelta;
use orchestration_api::accounts::{
    DeviceRegistration, PairingRequestView, PublishPeerAddressRequest,
};
use orchestration_api::routes::{DEVICE_PEER_ADDRESS, PAIRING_SESSIONS};
use orchestration_core::device::DeviceRole;
use orchestration_security::identity::DeviceIdentity;
use orchestration_security::machine_fingerprints::fingerprint_machine;
use orchestration_security::peer_addresses::sign_peer_address;
use orchestration_server::RUNNER_PRESENCE_TIMEOUT;
use proptest::prelude::*;

use crate::device_role_fixtures::{
    device_role, pair_registration, read_state,
};
use crate::fixtures::{
    Account, create_account, identity_from_seed, pair_device, registration_for,
};
use crate::pairing_fixtures::{
    approve_session, join_session, send_join, start_pairing,
};
use crate::server_group_fixtures::{address_with_key, start_group};
use crate::test_client::{TestResponse, TestServer, block_on};

const EARLIER_SEED: u8 = 74;
const LATER_SEED: u8 = 75;
const APPROVER_SEED: u8 = 76;
const ENDPOINT_FILL: u8 = 9;
const EARLIER_NAME: &str = "earlier-install";
const LATER_NAME: &str = "later-install";
const LONGEST_SILENCE_SECONDS: i64 = 180;

fn registration_on_machine(
    seed: u8,
    name: &str,
    role: DeviceRole,
    machine_id: &str,
) -> DeviceRegistration {
    DeviceRegistration {
        machine_fingerprint: Some(fingerprint_machine(machine_id)),
        ..registration_for(&identity_from_seed(seed), name, role)
    }
}

async fn publish_fingerprint(
    test: &TestServer,
    device: &DeviceIdentity,
    machine_fingerprint: Option<String>,
) -> TestResponse {
    let address = address_with_key(ENDPOINT_FILL);
    let request = PublishPeerAddressRequest {
        address: sign_peer_address(device, &address, test.now()),
        machine_fingerprint,
    };
    test.put(device, DEVICE_PEER_ADDRESS, &request).await
}

async fn join_from_machine(
    test: &TestServer,
    account: &Account,
    machine_id: &str,
) -> StatusCode {
    let session = start_pairing(test, account).await;
    let role = DeviceRole::Client;
    let registration =
        registration_on_machine(LATER_SEED, LATER_NAME, role, machine_id);
    send_join(test, &session.code, registration).await.status
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(10))]

    #[test]
    fn test_require_valid_fingerprint_property_malformed_ones_are_refused(
        malformed in "([0-9a-f]{0,63}|[0-9a-f]{65,80}|[g-z]{64})",
    ) {
        let test = TestServer::start();
        let (joined, published) = block_on(async {
            let account = create_account(&test).await;
            let session = start_pairing(&test, &account).await;
            let role = DeviceRole::Client;
            let registration = DeviceRegistration {
                machine_fingerprint: Some(malformed.clone()),
                ..registration_on_machine(LATER_SEED, LATER_NAME, role, "")
            };
            let joined = send_join(&test, &session.code, registration).await;
            let owner = &account.owner;
            let published =
                publish_fingerprint(&test, owner, Some(malformed)).await;
            (joined, published)
        });

        prop_assert_eq!(joined.status, StatusCode::UNPROCESSABLE_ENTITY);
        prop_assert_eq!(published.status, StatusCode::UNPROCESSABLE_ENTITY);
        for device in read_state(&test).devices.values() {
            prop_assert_eq!(&device.machine_fingerprint, &None);
        }
    }

    #[test]
    fn test_publish_peer_address_property_a_known_fingerprint_stays(
        machine_id in "[A-F0-9-]{1,36}",
        silent_publish_count in 0_usize..3,
    ) {
        let test = TestServer::start();
        let fingerprint = fingerprint_machine(&machine_id);
        let owner = block_on(async {
            let account = create_account(&test).await;
            let owner = account.owner;
            let known = Some(fingerprint.clone());
            publish_fingerprint(&test, &owner, known).await;
            for _ in 0..silent_publish_count {
                publish_fingerprint(&test, &owner, None).await;
            }
            owner
        });

        let state = read_state(&test);
        let device = &state.devices[&owner.device_id()];
        prop_assert_eq!(&device.machine_fingerprint, &Some(fingerprint));
    }

    #[test]
    fn test_refuse_machine_in_use_property_only_a_silent_install_is_replaced(
        machine_id in "[A-F0-9-]{1,36}",
        role in device_role(),
        silent_seconds in 0..LONGEST_SILENCE_SECONDS,
    ) {
        let test = TestServer::start();
        let earlier = identity_from_seed(EARLIER_SEED);
        let joined = block_on(async {
            let account = create_account(&test).await;
            let registration = registration_on_machine(
                EARLIER_SEED,
                EARLIER_NAME,
                role,
                &machine_id,
            );
            pair_registration(&test, &account, &registration).await;
            publish_fingerprint(&test, &earlier, None).await;
            test.clock.advance(TimeDelta::seconds(silent_seconds));
            join_from_machine(&test, &account, &machine_id).await
        });

        let silence = TimeDelta::seconds(silent_seconds);
        let expected = if silence > RUNNER_PRESENCE_TIMEOUT {
            StatusCode::CREATED
        } else {
            StatusCode::CONFLICT
        };
        prop_assert_eq!(joined, expected);
    }

    #[test]
    fn test_replace_earlier_registrations_property_one_install_per_machine(
        machine_id in "[A-F0-9-]{1,36}",
        other_machine_id in "[a-f]{1,36}",
        is_same_machine in any::<bool>(),
        role in device_role(),
    ) {
        let test = TestServer::start();
        let (replaced_name, approved) = block_on(async {
            let account = create_account(&test).await;
            let earlier = registration_on_machine(
                EARLIER_SEED,
                EARLIER_NAME,
                role,
                &machine_id,
            );
            pair_registration(&test, &account, &earlier).await;
            let silence = RUNNER_PRESENCE_TIMEOUT + TimeDelta::seconds(1);
            test.clock.advance(silence);

            let later_machine_id = if is_same_machine {
                &machine_id
            } else {
                &other_machine_id
            };
            let later = registration_on_machine(
                LATER_SEED,
                LATER_NAME,
                role,
                later_machine_id,
            );
            let session = start_pairing(&test, &account).await;
            join_session(&test, &session.code, later.clone()).await;
            let path = format!("{PAIRING_SESSIONS}/{}", session.code);
            let view: PairingRequestView =
                test.get(&account.owner, &path).await.json();
            let replaced_name =
                view.joining.and_then(|joining| joining.replaces);
            let approved =
                approve_session(&test, &account, &session.code, &later).await;
            (replaced_name, approved)
        });

        prop_assert_eq!(approved.status, StatusCode::OK);
        let expected_name = is_same_machine.then(|| EARLIER_NAME.to_owned());
        prop_assert_eq!(replaced_name, expected_name);
        let state = read_state(&test);
        let earlier_id = identity_from_seed(EARLIER_SEED).device_id();
        let later_id = identity_from_seed(LATER_SEED).device_id();
        prop_assert_eq!(state.devices[&earlier_id].revoked, is_same_machine);
        prop_assert!(!state.devices[&later_id].revoked);
        prop_assert_eq!(
            state.workspace_keys.contains_key(&earlier_id),
            !is_same_machine
        );
    }

    #[test]
    fn test_refuse_machine_in_use_property_the_approver_is_never_replaced(
        machine_id in "[A-F0-9-]{1,36}",
        silent_seconds in 0..LONGEST_SILENCE_SECONDS,
    ) {
        let test = TestServer::start();
        let joined = block_on(async {
            let account = create_account(&test).await;
            let fingerprint = Some(fingerprint_machine(&machine_id));
            publish_fingerprint(&test, &account.owner, fingerprint).await;
            test.clock.advance(TimeDelta::seconds(silent_seconds));
            join_from_machine(&test, &account, &machine_id).await
        });

        prop_assert_eq!(joined, StatusCode::CONFLICT);
    }

    #[test]
    fn test_refuse_machine_in_use_property_the_active_server_stays(
        machine_id in "[A-F0-9-]{1,36}",
        names_the_active_device in any::<bool>(),
        extra_seconds in 1..LONGEST_SILENCE_SECONDS,
    ) {
        let joined = block_on(async {
            let fixture = start_group().await;
            let test = &fixture.active;
            let approver = identity_from_seed(APPROVER_SEED);
            let role = DeviceRole::Client;
            pair_device(test, &fixture.account, &approver, "phone", role)
                .await;
            let machine_owner = if names_the_active_device {
                &fixture.account.owner
            } else {
                &fixture.backup_device
            };
            let fingerprint = Some(fingerprint_machine(&machine_id));
            publish_fingerprint(test, machine_owner, fingerprint).await;
            let silence =
                RUNNER_PRESENCE_TIMEOUT + TimeDelta::seconds(extra_seconds);
            test.clock.advance(silence);
            let approving_account = Account {
                owner: approver,
                workspace_id: fixture.account.workspace_id,
            };
            join_from_machine(test, &approving_account, &machine_id).await
        });

        let expected = if names_the_active_device {
            StatusCode::CONFLICT
        } else {
            StatusCode::CREATED
        };
        prop_assert_eq!(joined, expected);
    }
}
