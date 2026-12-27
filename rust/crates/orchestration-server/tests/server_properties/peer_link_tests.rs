use std::net::SocketAddr;

use axum::http::StatusCode;
use orchestration_api::accounts::PublishPeerAddressRequest;
use orchestration_core::device::{Device, DeviceRole};
use orchestration_security::peer_addresses::sign_peer_address;
use proptest::prelude::*;

use crate::fixtures::{
    create_account, identity_from_seed, link_address_of, pair_device,
};
use crate::test_client::{TestServer, block_on};

const PEER_ADDRESS_PATH: &str = "/devices/peer-address";
const RUNNER_SEED: u8 = 61;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(6))]

    #[test]
    fn test_publish_peer_address_property_rejects_forged_signatures(
        port in any::<u16>(),
        forged_signature in proptest::collection::vec(any::<u8>(), 0..80),
    ) {
        let test = TestServer::start();
        let (status, stored, registered) = block_on(async {
            let account = create_account(&test).await;
            let registered = link_address_of(&account.owner);
            let mut address = registered.clone();
            address.direct_addresses =
                vec![SocketAddr::from(([127, 0, 0, 1], port))];
            let mut signed =
                sign_peer_address(&account.owner, &address, test.now());
            signed.signature = forged_signature;
            let request = PublishPeerAddressRequest {
                address: signed,
                machine_fingerprint: None,
            };
            let published =
                test.put(&account.owner, PEER_ADDRESS_PATH, &request).await;
            let devices: Vec<Device> =
                test.get(&account.owner, "/devices").await.json();
            let mut stored = Vec::new();
            for device in devices {
                stored.push(device.peer_address.map(|signed| signed.address));
            }
            (published.status, stored, registered)
        });

        prop_assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        prop_assert_eq!(stored, vec![Some(registered)]);
    }

    #[test]
    fn test_publish_peer_address_property_each_device_names_only_itself(
        port in any::<u16>(),
    ) {
        let test = TestServer::start();
        let status = block_on(async {
            let account = create_account(&test).await;
            let runner = identity_from_seed(RUNNER_SEED);
            let role = DeviceRole::Runner;
            pair_device(&test, &account, &runner, "office", role).await;
            let mut address = link_address_of(&account.owner);
            address.direct_addresses =
                vec![SocketAddr::from(([127, 0, 0, 1], port))];
            let request = PublishPeerAddressRequest {
                address: sign_peer_address(
                    &account.owner,
                    &address,
                    test.now(),
                ),
                machine_fingerprint: None,
            };
            test.put(&runner, PEER_ADDRESS_PATH, &request).await.status
        });

        prop_assert_eq!(status, StatusCode::FORBIDDEN);
    }
}
