use std::net::{Ipv4Addr, UdpSocket};

use orchestration_p2p::peer_address::PeerAddress;
use proptest::prelude::*;
use serde_json::{Value, json};

use crate::node_runtime_properties::announcement_steps::{
    PROBLEM_LIMIT, announce_and_list_after, count_publishing,
    create_account_on, forget_after_announcing, read_listed_own_address,
    start_with_account, wait_for_problem, wait_ticks,
};
use crate::node_runtime_properties::peer_publishing::{
    read_announcement, wait_for_announcement,
};
use crate::support::test_device::{TestDevice, fail};
use crate::support::test_server::TestServer;
use crate::support::waiting::wait_for;

const ANNOUNCER_CASES: u32 = 2;
const MOST_TICKS: u32 = 3;

fn find_loopback_port(address: &PeerAddress) -> Option<u16> {
    address
        .direct_addresses
        .iter()
        .find(|direct| direct.ip() == Ipv4Addr::LOCALHOST)
        .map(std::net::SocketAddr::port)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(ANNOUNCER_CASES))]

    #[test]
    fn test_start_announcer_property_publishes_once_an_account_exists(
        tick_count in 0..MOST_TICKS,
    ) {
        let listing = announce_and_list_after(tick_count).map_err(fail)?;

        prop_assert_eq!(listing.listed, json!(listing.announced));
        let announcement = read_announcement(&listing.device).map_err(fail)?;
        prop_assert_eq!(&announcement["problem"], &Value::Null);
        prop_assert!(count_publishing(&listing.server) >= 1);
    }

    #[test]
    fn test_start_announcer_property_stays_quiet_without_an_account(
        tick_count in 1..=MOST_TICKS,
    ) {
        let device = TestDevice::start().map_err(fail)?;

        wait_ticks(tick_count);

        let announcement = read_announcement(&device).map_err(fail)?;
        let quiet = json!({ "published_address": null, "problem": null });
        prop_assert_eq!(announcement, quiet);
    }

    #[test]
    fn test_start_announcer_property_announces_again_after_a_restart(
        restart_count in 1_usize..3,
    ) {
        let (server, mut device) = start_with_account().map_err(fail)?;
        let first = wait_for_announcement(&device).map_err(fail)?;

        for _ in 0..restart_count {
            device = device.stop_and_start_again().map_err(fail)?;
            let announced = wait_for_announcement(&device).map_err(fail)?;
            let listed = read_listed_own_address(&device).map_err(fail)?;
            prop_assert_eq!(
                announced.endpoint_public_key,
                first.endpoint_public_key
            );
            prop_assert_eq!(listed, json!(announced));
        }
        prop_assert!(count_publishing(&server) > restart_count);
    }

    #[test]
    fn test_announce_when_changed_property_an_unchanged_address_is_quiet(
        tick_count in 1..=MOST_TICKS,
    ) {
        let (server, device) = start_with_account().map_err(fail)?;
        wait_for_announcement(&device).map_err(fail)?;
        let published_count = count_publishing(&server);

        wait_ticks(tick_count);

        prop_assert_eq!(published_count, 1);
        prop_assert_eq!(count_publishing(&server), published_count);
    }

    #[test]
    fn test_announce_when_changed_property_a_lost_server_is_a_problem(
        _seed in any::<u8>(),
    ) {
        let (server, device) = start_with_account().map_err(fail)?;
        server.stop().map_err(fail)?;
        let device = device.stop_and_start_again().map_err(fail)?;

        let problem = wait_for_problem(&device).map_err(fail)?;
        let unpublished = read_announcement(&device).map_err(fail)?;
        server.start_again().map_err(fail)?;
        let announced = wait_for_announcement(&device).map_err(fail)?;
        let recovered = read_announcement(&device).map_err(fail)?;

        prop_assert!(!problem.trim().is_empty());
        prop_assert_eq!(&unpublished["published_address"], &Value::Null);
        prop_assert_eq!(&recovered["problem"], &Value::Null);
        let listed = read_listed_own_address(&device).map_err(fail)?;
        prop_assert_eq!(listed, json!(announced));
    }

    #[test]
    fn test_announce_when_changed_property_a_new_account_gets_the_address(
        _seed in any::<u8>(),
    ) {
        let (first_server, device) = forget_after_announcing().map_err(fail)?;
        let second_server = TestServer::start().map_err(fail)?;
        create_account_on(&device, &second_server).map_err(fail)?;

        let listed = wait_for(PROBLEM_LIMIT, "the new server to learn it", || {
            let listed = read_listed_own_address(&device)?;
            Ok((!listed.is_null()).then_some(listed))
        });

        prop_assert!(listed.is_ok(), "{:?}", listed);
        prop_assert_eq!(count_publishing(&second_server), 1);
        drop(first_server);
    }

    #[test]
    fn test_node_runtime_drop_property_stops_announcing_and_frees_the_port(
        tick_count in 1..=MOST_TICKS,
    ) {
        let (server, device) = start_with_account().map_err(fail)?;
        let announced = wait_for_announcement(&device).map_err(fail)?;
        let peer_port = find_loopback_port(&announced);

        drop(device);
        let request_count = server.recorded_requests().len();
        wait_ticks(tick_count);

        prop_assert_eq!(server.recorded_requests().len(), request_count);
        let peer_port = peer_port.ok_or_else(|| fail("no loopback port"))?;
        let rebound = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, peer_port));
        prop_assert!(rebound.is_ok(), "{:?}", rebound);
    }
}
