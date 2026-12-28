use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;
use std::{fs, io};

use orchestration_node::link_network::{
    choose_waiting_ip, keep_watching_networks, list_waiting_ports,
    reopen_front_door,
};
use orchestration_node::link_point::LinkPoint;
use orchestration_node::node_configuration::{
    LinkNetworkChoice, NodeConfiguration,
};
use orchestration_p2p::surroundings::NetworkReach;
use proptest::prelude::*;
use serde_json::json;
use tempfile::TempDir;
use tokio::time::timeout;

use crate::link_properties::link_runtime::{
    build_paused_runtime, build_runtime,
};
use crate::support::link_points::open_own_door;
use crate::support::peer_samples::any_secret;
use crate::support::property_failure::fail;

const PORT_FILE_NAME: &str = "link-port.json";
const PORT_ROUTERS_LET_IN: u16 = 500;
const WATCHING_TIME: Duration = Duration::from_secs(60);

proptest! {
    #![proptest_config(ProptestConfig::with_cases(16))]

    #[test]
    fn test_open_front_door_property_this_computer_is_all_it_names(
        secret in any_secret(),
    ) {
        let runtime = build_runtime()?;
        let _entered = runtime.enter();

        let front_door = open_own_door().map_err(fail)?;
        let point = LinkPoint::open(&front_door, &secret).map_err(fail)?;

        let places = point.address().direct_addresses;
        prop_assert_eq!(&places, &vec![front_door.place()]);
        prop_assert!(front_door.place().ip().is_loopback());
    }

    #[test]
    fn test_reopen_front_door_property_the_port_stays_the_same(
        reopening_count in 1_usize..5,
    ) {
        let directory = TempDir::new()?;
        let port_path = directory.path().join(PORT_FILE_NAME);

        let mut ports = Vec::new();
        for _ in 0..=reopening_count {
            let runtime = build_runtime()?;
            let _entered = runtime.enter();
            let front_door = reopen_front_door(
                LinkNetworkChoice::ThisComputer,
                &port_path,
                NetworkReach::AnyNetwork,
            )
            .map_err(fail)?;
            ports.push(front_door.place().port());
        }

        prop_assert!(ports.iter().all(|port| *port == ports[0]));
    }

    #[test]
    fn test_reopen_front_door_property_a_damaged_port_record_is_replaced(
        damaged_record in prop::collection::vec(any::<u8>(), 0..24),
    ) {
        let directory = TempDir::new()?;
        let port_path = directory.path().join(PORT_FILE_NAME);
        fs::write(&port_path, &damaged_record)?;
        let runtime = build_runtime()?;
        let _entered = runtime.enter();

        let front_door = reopen_front_door(
            LinkNetworkChoice::ThisComputer,
            &port_path,
            NetworkReach::AnyNetwork,
        )
        .map_err(fail)?;

        let recorded_port: u16 = serde_json::from_slice(&fs::read(&port_path)?)
            .map_err(fail)?;
        prop_assert_eq!(recorded_port, front_door.place().port());
    }

    #[test]
    fn test_keep_watching_networks_property_failed_readings_are_outlived(
        failure_count in 1_usize..6,
    ) {
        let reading_count = AtomicUsize::new(0);
        let read_cards = || {
            let earlier_count = reading_count.fetch_add(1, Ordering::Relaxed);
            if earlier_count < failure_count {
                Err(io::Error::other("the cards are not readable"))
            } else {
                Ok(Vec::new())
            }
        };

        build_paused_runtime()?.block_on(async {
            let front_door = open_own_door().map_err(fail)?;
            let watching = keep_watching_networks(
                front_door.clone(),
                LinkNetworkChoice::EveryNetwork,
                read_cards,
            );
            prop_assert!(timeout(WATCHING_TIME, watching).await.is_err());
            prop_assert!(front_door.own_places().is_empty());
            Ok(())
        })?;
    }

    #[test]
    fn test_choose_waiting_ip_property_this_computer_waits_for_itself_alone(
        choice in prop_oneof![
            Just(LinkNetworkChoice::EveryNetwork),
            Just(LinkNetworkChoice::ThisComputer),
        ],
    ) {
        let ip = choose_waiting_ip(choice);

        let is_far = choice == LinkNetworkChoice::EveryNetwork;
        prop_assert_eq!(ip.is_unspecified(), is_far);
        prop_assert_eq!(ip.is_loopback(), !is_far);
    }

    #[test]
    fn test_list_waiting_ports_property_only_far_links_need_the_open_port(
        earlier_port in prop::option::of(1_u16..),
    ) {
        let own_ports =
            list_waiting_ports(LinkNetworkChoice::ThisComputer, earlier_port);
        let every_ports =
            list_waiting_ports(LinkNetworkChoice::EveryNetwork, earlier_port);

        let expected_ports = Vec::from_iter(earlier_port);
        prop_assert_eq!(&every_ports[1..], expected_ports.as_slice());
        prop_assert_eq!(every_ports[0], PORT_ROUTERS_LET_IN);
        prop_assert_eq!(own_ports, expected_ports);
    }

    #[test]
    fn test_from_json_property_links_reach_every_network_unless_told(
        data_directory in "[a-z]{1,12}",
        is_told in any::<bool>(),
    ) {
        let mut configuration = json!({
            "data_directory": data_directory,
            "identity_store": "file",
        });
        if is_told {
            configuration["link_network"] = json!("this_computer");
        }

        let read = NodeConfiguration::from_json(&configuration.to_string())
            .map_err(fail)?;

        let expected = if is_told {
            LinkNetworkChoice::ThisComputer
        } else {
            LinkNetworkChoice::EveryNetwork
        };
        prop_assert_eq!(read.link_network, expected);
    }
}
