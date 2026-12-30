use std::time::Duration;

use agon_modules::devices::ServerAddress;
use proptest::prelude::*;
use serde_json::json;
use tokio::time::timeout;

use crate::device::link_properties::link_runtime::build_runtime;
use crate::device::link_properties::own_computer_node::OwnComputerNode;
use crate::device::link_properties::pairing_steps::{
    count_devices, pair, read_server_address, start_host,
};
use crate::support::json_text::read_text;
use crate::support::link_points::open_point;
use crate::support::peer_samples::any_secret;
use crate::support::property_failure::fail;

const HOSTING_CASES: u32 = 2;
const REVOKING_CASES: u32 = 1;
const SILENCE_LIMIT: Duration = Duration::from_secs(2);

proptest! {
    #![proptest_config(ProptestConfig::with_cases(HOSTING_CASES))]

    #[test]
    fn test_keep_callers_known_property_a_stranger_gets_no_answer(
        stranger_secret in any_secret(),
    ) {
        let host = start_host().map_err(fail)?;
        let address_text = read_server_address(&host).map_err(fail)?;
        let parsed = ServerAddress::parse(&address_text).map_err(fail)?;
        let ServerAddress::Peer(server) = parsed else {
            return Err(fail("the hosted server has no peer address"));
        };

        let is_answered = build_runtime()?.block_on(async {
            let stranger = open_point(&stranger_secret)?;
            let calling = stranger.call_server(&server);
            let called = timeout(SILENCE_LIMIT, calling).await;
            Ok::<_, agon_modules::devices::NodeError>(
                matches!(called, Ok(Ok(_))),
            )
        }).map_err(fail)?;

        prop_assert!(!is_answered);
    }

    #[test]
    fn test_keep_callers_known_property_a_restart_keeps_paired_devices(
        host_restarts in any::<bool>(),
    ) {
        let mut host = start_host().map_err(fail)?;
        let mut joiner = OwnComputerNode::start().map_err(fail)?;
        pair(&host, &joiner).map_err(fail)?;

        if host_restarts {
            host = host.restart().map_err(fail)?;
        } else {
            joiner = joiner.restart().map_err(fail)?;
        }

        prop_assert_eq!(count_devices(&joiner), Ok(2));
        prop_assert_eq!(count_devices(&host), Ok(2));
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(REVOKING_CASES))]

    #[test]
    fn test_keep_callers_known_property_a_revoked_device_is_cut_off(
        asks_before in 0..3_usize,
    ) {
        let host = start_host().map_err(fail)?;
        let joiner = OwnComputerNode::start().map_err(fail)?;
        pair(&host, &joiner).map_err(fail)?;
        for _ask in 0..asks_before {
            prop_assert_eq!(count_devices(&joiner), Ok(2));
        }

        let status =
            joiner.run(&json!({ "command": "status" })).map_err(fail)?;
        let device_id = read_text(&status, "/device_id").map_err(fail)?;
        host.run(&json!({
            "command": "revoke_device",
            "device_id": device_id,
        })).map_err(fail)?;

        prop_assert!(count_devices(&joiner).is_err());
        prop_assert!(count_devices(&host).is_ok());
    }
}
