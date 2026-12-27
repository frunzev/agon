use axum::http::StatusCode;
use chrono::{DateTime, TimeDelta, Utc};
use orchestration_api::accounts::{
    DeviceRegistration, PublishPeerAddressRequest,
};
use orchestration_api::routes::DEVICE_PEER_ADDRESS;
use orchestration_core::device::DeviceRole;
use orchestration_core::peer_address::PeerAddress;
use orchestration_security::identity::DeviceIdentity;
use orchestration_security::machine_fingerprints::fingerprint_machine;
use orchestration_security::peer_addresses::sign_peer_address;
use proptest::prelude::*;

use crate::device_role_fixtures::pair_registration;
use crate::fixtures::{
    create_account, identity_from_seed, link_address_of, pair_device,
    registration_for,
};
use crate::pairing_fixtures::{send_join, start_pairing};
use crate::removal_fixtures::revoke;
use crate::saved_state::read_state;
use crate::test_client::{TestResponse, TestServer, block_on};

const CASES: u32 = 8;
const VICTIM_SEED: u8 = 31;
const HOSTILE_SEED: u8 = 32;
const JOINER_SEED: u8 = 90;
const MOST_ADDRESSES: usize = 16;
const NO_KEY: [u8; 32] = [0; 32];
const LONGEST_DELAY_SECONDS: i64 = 100_000;

#[derive(Clone, Copy, Debug)]
enum Flaw {
    EndpointKey,
    DoorKey,
    AddressCount(usize),
}

fn any_flaw() -> impl Strategy<Value = Flaw> {
    prop_oneof![
        Just(Flaw::EndpointKey),
        Just(Flaw::DoorKey),
        (MOST_ADDRESSES + 1..60).prop_map(Flaw::AddressCount),
    ]
}

fn spoil(mut address: PeerAddress, flaw: Flaw) -> PeerAddress {
    match flaw {
        Flaw::EndpointKey => address.endpoint_public_key = NO_KEY,
        Flaw::DoorKey => address.door_public_key = NO_KEY,
        Flaw::AddressCount(count) => return place_at(address, 500, count),
    }
    address
}

fn place_at(mut address: PeerAddress, port: u16, count: usize) -> PeerAddress {
    address.direct_addresses = vec![([192, 0, 2, 1], port).into(); count];
    address
}

async fn publish(
    test: &TestServer,
    device: &DeviceIdentity,
    address: &PeerAddress,
    published_at: DateTime<Utc>,
    machine_fingerprint: Option<String>,
) -> TestResponse {
    let request = PublishPeerAddressRequest {
        address: sign_peer_address(device, address, published_at),
        machine_fingerprint,
    };
    test.put(device, DEVICE_PEER_ADDRESS, &request).await
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CASES))]

    #[test]
    fn test_refuse_foreign_fingerprint_property_no_device_takes_anothers(
        is_victim_removed in any::<bool>(),
        machine_id in "[A-F0-9-]{1,36}",
    ) {
        let test = TestServer::start();
        let hostile = identity_from_seed(HOSTILE_SEED);
        let victim = identity_from_seed(VICTIM_SEED);
        let fingerprint = fingerprint_machine(&machine_id);
        let (stolen, own) = block_on(async {
            let account = create_account(&test).await;
            let role = DeviceRole::Client;
            let registration = DeviceRegistration {
                machine_fingerprint: Some(fingerprint.clone()),
                ..registration_for(&victim, "victim", role)
            };
            pair_registration(&test, &account, &registration).await;
            if is_victim_removed {
                revoke(&test, &account, VICTIM_SEED).await;
            }
            pair_device(&test, &account, &hostile, "hostile", role).await;
            let own_fingerprint = fingerprint_machine("another machine");
            let address = link_address_of(&hostile);
            let now = test.now();
            let stolen =
                publish(&test, &hostile, &address, now, Some(fingerprint));
            let stolen = stolen.await;
            let own =
                publish(&test, &hostile, &address, now, Some(own_fingerprint));
            (stolen, own.await)
        });

        prop_assert_eq!(stolen.status, StatusCode::CONFLICT);
        prop_assert_eq!(own.status, StatusCode::OK);
    }

    #[test]
    fn test_require_signed_address_property_useless_addresses_are_refused(
        flaw in any_flaw(),
        is_joining in any::<bool>(),
    ) {
        let test = TestServer::start();
        let joiner = identity_from_seed(JOINER_SEED);
        let useless = spoil(link_address_of(&joiner), flaw);
        let response = block_on(async {
            let account = create_account(&test).await;
            let role = DeviceRole::Client;
            if is_joining {
                let code = start_pairing(&test, &account).await.code;
                let signed = sign_peer_address(&joiner, &useless, test.now());
                let registration = DeviceRegistration {
                    peer_address: Some(signed),
                    ..registration_for(&joiner, "joiner", role)
                };
                return send_join(&test, &code, registration).await;
            }
            pair_device(&test, &account, &joiner, "joiner", role).await;
            publish(&test, &joiner, &useless, test.now(), None).await
        });

        prop_assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
    }

    #[test]
    fn test_store_peer_address_property_an_older_address_never_returns(
        delay_seconds in -LONGEST_DELAY_SECONDS..LONGEST_DELAY_SECONDS,
    ) {
        let test = TestServer::start();
        let (owner, first, second) = block_on(async {
            let owner = create_account(&test).await.owner;
            let first = place_at(link_address_of(&owner), 1111, 1);
            let second = place_at(link_address_of(&owner), 2222, 1);
            let now = test.now();
            let later = now + TimeDelta::seconds(delay_seconds);
            publish(&test, &owner, &first, now, None).await;
            publish(&test, &owner, &second, later, None).await;
            (owner, first, second)
        });

        let state = read_state(&test);
        let stored = state.devices[&owner.device_id()].peer_address.clone();
        let expected = if delay_seconds < 0 { first } else { second };
        prop_assert_eq!(stored.map(|signed| signed.address), Some(expected));
    }
}
