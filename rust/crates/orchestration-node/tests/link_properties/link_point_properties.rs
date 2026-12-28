use std::time::Duration;

use orchestration_core::peer_address::PeerAddress;
use orchestration_node::link_point::LinkPoint;
use orchestration_node::node_error::NodeError;
use orchestration_p2p::peer_link::PeerLink;
use proptest::prelude::*;
use tokio::time::timeout;

use crate::link_properties::link_runtime::build_runtime;
use crate::support::link_points::open_point;
use crate::support::peer_samples::{any_peer_address, any_secret};
use crate::support::property_failure::fail;

const LINK_CASES: u32 = 6;
const LINK_LIMIT: Duration = Duration::from_secs(5);
const SILENCE_LIMIT: Duration = Duration::from_secs(1);
const NO_KEY: [u8; 32] = [0; 32];

async fn link(
    caller: &LinkPoint,
    answerer: &LinkPoint,
    limit: Duration,
) -> Option<(PeerLink, PeerLink)> {
    let endpoint = answerer.endpoint();
    let answerer_address = answerer.address();
    let linking = async {
        tokio::try_join!(
            caller.call_device(&answerer_address),
            endpoint.accept(),
        )
    };
    timeout(limit, linking).await.ok()?.ok()
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(LINK_CASES))]

    #[test]
    fn test_know_devices_property_only_a_listed_device_links(
        secrets in [any_secret(), any_secret(), any_secret()],
        other in any_peer_address(),
    ) {
        let (is_listed_linked, is_stranger_linked) =
            build_runtime()?.block_on(async {
                let listed = open_point(&secrets[0])?;
                let stranger = open_point(&secrets[1])?;
                let callee = open_point(&secrets[2])?;
                callee.know_devices(vec![other, listed.address()]);
                let strange = link(&stranger, &callee, SILENCE_LIMIT).await;
                let expected = link(&listed, &callee, LINK_LIMIT).await;
                Ok::<_, NodeError>((expected.is_some(), strange.is_some()))
            }).map_err(fail)?;

        prop_assert!(is_listed_linked);
        prop_assert!(!is_stranger_linked);
    }

    #[test]
    fn test_know_devices_property_a_removed_device_is_cut_off(
        secrets in [any_secret(), any_secret()],
        other in any_peer_address(),
        words in prop::collection::vec(any::<u8>(), 1..64),
    ) {
        let (is_over, links_again) = build_runtime()?.block_on(async {
            let caller = open_point(&secrets[0])?;
            let callee = open_point(&secrets[1])?;
            callee.know_devices(vec![caller.address()]);
            let linked = link(&caller, &callee, LINK_LIMIT).await;
            let Some((mut dialed, mut answered)) = linked else {
                return Ok((false, false));
            };
            callee.know_devices(vec![other]);
            let _is_sent = dialed.sender.send_frame(&words).await;
            let listening = answered.receiver.receive_frame();
            let heard = timeout(LINK_LIMIT, listening).await;
            let relinked = link(&caller, &callee, SILENCE_LIMIT).await;
            let is_over = matches!(heard, Ok(Err(_) | Ok(None)));
            Ok::<_, NodeError>((is_over, relinked.is_some()))
        }).map_err(fail)?;

        prop_assert!(is_over);
        prop_assert!(!links_again);
    }

    #[test]
    fn test_know_devices_property_a_bad_entry_locks_out_nobody_else(
        secrets in [any_secret(), any_secret()],
        other in any_peer_address(),
        position in 0..4_usize,
    ) {
        let is_linked = build_runtime()?.block_on(async {
            let caller = open_point(&secrets[0])?;
            let callee = open_point(&secrets[1])?;
            let without_door = PeerAddress {
                door_public_key: NO_KEY,
                ..other.clone()
            };
            let mut devices =
                vec![callee.address(), without_door, other];
            devices.insert(position, caller.address());
            callee.know_devices(devices);
            Ok::<_, NodeError>(
                link(&caller, &callee, LINK_LIMIT).await.is_some(),
            )
        }).map_err(fail)?;

        prop_assert!(is_linked);
    }

    #[test]
    fn test_know_servers_property_servers_and_devices_never_replace_each_other(
        secrets in [any_secret(), any_secret()],
        other in any_peer_address(),
        is_server in any::<bool>(),
    ) {
        let is_linked = build_runtime()?.block_on(async {
            let caller = open_point(&secrets[0])?;
            let callee = open_point(&secrets[1])?;
            if is_server {
                callee.know_servers(vec![caller.address()]);
                callee.know_devices(vec![other]);
            } else {
                callee.know_devices(vec![caller.address()]);
                callee.know_servers(vec![other]);
            }
            Ok::<_, NodeError>(
                link(&caller, &callee, LINK_LIMIT).await.is_some(),
            )
        }).map_err(fail)?;

        prop_assert!(is_linked);
    }
}
