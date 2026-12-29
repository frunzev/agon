use axum::http::StatusCode;
use orchestration_api::accounts::{
    DeviceRegistration, PublishPeerAddressRequest,
};
use orchestration_api::routes::DEVICE_PEER_ADDRESS;
use orchestration_core::device::DeviceRole;
use orchestration_core::peer_address::PeerAddress;
use orchestration_core::server_group::ServerMember;
use orchestration_security::identity::DeviceIdentity;
use orchestration_security::peer_addresses::sign_peer_address;
use orchestration_security::server_group::{
    ServerKeys, sign_server_membership,
};
use proptest::prelude::*;

use crate::fixtures::{
    Account, create_account, identity_from_seed, link_address_of, pair_device,
    registration_for,
};
use crate::pairing_fixtures::{send_join, start_pairing};
use crate::removal_fixtures::revoke;
use crate::saved_state::read_state;
use crate::server_group_fixtures::{
    ACTIVE_ENDPOINT_FILL, BACKUP_ENDPOINT_FILL, address_with_key, join_group,
    start_group,
};
use crate::test_client::{TestResponse, TestServer, block_on};

const CASES: u32 = 8;
const JOINER_SEED: u8 = 90;
const JOINER_NAME: &str = "phone";

#[derive(Clone, Copy, Debug)]
enum Victim {
    Server,
    PairedDevice,
    RemovedDevice,
}

fn any_victim() -> impl Strategy<Value = Victim> {
    prop_oneof![
        Just(Victim::Server),
        Just(Victim::PairedDevice),
        Just(Victim::RemovedDevice),
    ]
}

#[derive(Clone, Copy, Debug)]
enum TakenKey {
    Endpoint,
    Door,
    Courier,
}

fn any_taken_key() -> impl Strategy<Value = TakenKey> {
    prop_oneof![
        Just(TakenKey::Endpoint),
        Just(TakenKey::Door),
        Just(TakenKey::Courier),
    ]
}

async fn pair_and_remove_joiner(test: &TestServer, account: &Account) {
    let joiner = identity_from_seed(JOINER_SEED);
    let role = DeviceRole::Client;
    pair_device(test, account, &joiner, JOINER_NAME, role).await;
    revoke(test, account, JOINER_SEED).await;
}

fn take_one_key(
    own: PeerAddress,
    victim: &PeerAddress,
    taken_key: TakenKey,
) -> PeerAddress {
    match taken_key {
        TakenKey::Endpoint => PeerAddress {
            endpoint_public_key: victim.endpoint_public_key,
            ..own
        },
        TakenKey::Door => PeerAddress {
            door_public_key: victim.door_public_key,
            ..own
        },
        TakenKey::Courier => PeerAddress {
            courier_public_key: victim.courier_public_key,
            ..own
        },
    }
}

async fn publish(
    test: &TestServer,
    device: &DeviceIdentity,
    address: &PeerAddress,
) -> TestResponse {
    let request = PublishPeerAddressRequest {
        address: sign_peer_address(device, address, test.now()),
        machine_fingerprint: None,
    };
    test.put(device, DEVICE_PEER_ADDRESS, &request).await
}

fn joiner_address() -> PeerAddress {
    link_address_of(&identity_from_seed(JOINER_SEED))
}

async fn publish_key_of_joiner(
    test: &TestServer,
    account: &Account,
    taken_key: TakenKey,
) -> TestResponse {
    let own_address = link_address_of(&account.owner);
    let taken = take_one_key(own_address, &joiner_address(), taken_key);
    publish(test, &account.owner, &taken).await
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CASES))]

    #[test]
    fn test_refuse_device_keys_property_no_device_takes_anothers_keys(
        taken_key in any_taken_key(),
        is_already_paired in any::<bool>(),
    ) {
        let test = TestServer::start();
        let joiner = identity_from_seed(JOINER_SEED);
        let response = block_on(async {
            let account = create_account(&test).await;
            let victim = link_address_of(&account.owner);
            let taken =
                take_one_key(joiner_address(), &victim, taken_key);
            let role = DeviceRole::Client;
            if is_already_paired {
                pair_device(&test, &account, &joiner, JOINER_NAME, role).await;
                return publish(&test, &joiner, &taken).await;
            }
            let code = start_pairing(&test, &account).await.code;
            let signed = sign_peer_address(&joiner, &taken, test.now());
            let registration = DeviceRegistration {
                peer_address: Some(signed),
                ..registration_for(&joiner, JOINER_NAME, role)
            };
            send_join(&test, &code, registration).await
        });

        prop_assert_eq!(response.status, StatusCode::CONFLICT);
    }

    #[test]
    fn test_join_pairing_property_a_device_may_join_without_an_address(
        joiner_name in "[a-z][a-z0-9-]{0,20}",
    ) {
        let test = TestServer::start();
        let joiner = identity_from_seed(JOINER_SEED);
        let response = block_on(async {
            let account = create_account(&test).await;
            let code = start_pairing(&test, &account).await.code;
            let registration = DeviceRegistration {
                peer_address: None,
                ..registration_for(&joiner, &joiner_name, DeviceRole::Client)
            };
            send_join(&test, &code, registration).await
        });

        prop_assert_eq!(response.status, StatusCode::CREATED);
    }

    #[test]
    fn test_refuse_device_keys_property_a_joining_device_keeps_its_keys(
        taken_key in any_taken_key(),
    ) {
        let test = TestServer::start();
        let joiner = identity_from_seed(JOINER_SEED);
        let response = block_on(async {
            let account = create_account(&test).await;
            let role = DeviceRole::Client;
            let code = start_pairing(&test, &account).await.code;
            let registration = registration_for(&joiner, JOINER_NAME, role);
            send_join(&test, &code, registration).await;
            publish_key_of_joiner(&test, &account, taken_key).await
        });

        prop_assert_eq!(response.status, StatusCode::CONFLICT);
    }

    #[test]
    fn test_refuse_device_keys_property_a_removed_devices_keys_stay_reserved(
        taken_key in any_taken_key(),
    ) {
        let test = TestServer::start();
        let response = block_on(async {
            let account = create_account(&test).await;
            pair_and_remove_joiner(&test, &account).await;
            publish_key_of_joiner(&test, &account, taken_key).await
        });

        prop_assert_eq!(response.status, StatusCode::CONFLICT);
    }

    #[test]
    fn test_refuse_server_keys_property_no_device_takes_a_servers_keys(
        taken_key in any_taken_key(),
        takes_from_backup in any::<bool>(),
        is_the_servers_own_device in any::<bool>(),
    ) {
        let fixture = block_on(start_group());
        let fill = if takes_from_backup {
            BACKUP_ENDPOINT_FILL
        } else {
            ACTIVE_ENDPOINT_FILL
        };
        let device = if takes_from_backup == is_the_servers_own_device {
            &fixture.backup_device
        } else {
            &fixture.account.owner
        };
        let own_address = link_address_of(device);
        let victim = address_with_key(fill);
        let taken = take_one_key(own_address, &victim, taken_key);

        let response = block_on(publish(&fixture.active, device, &taken));

        prop_assert_eq!(response.status, StatusCode::CONFLICT);
    }

    #[test]
    fn test_admit_member_property_no_server_takes_the_keys_of_another(
        taken_key in any_taken_key(),
        victim in any_victim(),
    ) {
        let fixture = block_on(start_group());
        let test = &fixture.active;
        block_on(pair_and_remove_joiner(test, &fixture.account));
        let victim = match victim {
            Victim::Server => address_with_key(ACTIVE_ENDPOINT_FILL),
            Victim::PairedDevice => link_address_of(&fixture.account.owner),
            Victim::RemovedDevice => joiner_address(),
        };
        let own_address = address_with_key(BACKUP_ENDPOINT_FILL);
        let taken = take_one_key(own_address, &victim, taken_key);
        let backup_keys = fixture.backup.server.public_identity();
        let server_keys = ServerKeys {
            signing_public_key: backup_keys.signing_public_key,
            endpoint_public_key: taken.endpoint_public_key,
            door_public_key: taken.door_public_key,
        };
        let device = &fixture.backup_device;
        let joined_at = fixture.active.now();
        let member = ServerMember {
            membership: sign_server_membership(
                device,
                &server_keys,
                joined_at,
            ),
            address: taken,
        };
        let group_before = read_state(&fixture.active).server_group;

        let response = block_on(join_group(&fixture.active, device, member));

        prop_assert_eq!(response.status, StatusCode::CONFLICT);
        prop_assert_eq!(
            read_state(&fixture.active).server_group,
            group_before,
        );
    }
}
