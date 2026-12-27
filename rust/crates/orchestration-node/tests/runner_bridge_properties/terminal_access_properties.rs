use std::collections::BTreeSet;

use orchestration_core::device::{Device, DeviceRole};
use orchestration_node::node_error::NodeError;
use orchestration_node::runner_bridge::{
    check_terminal_client, check_terminal_peer,
};
use orchestration_node::terminals::{
    LARGEST_TERMINAL_SIDE, check_terminal_size,
};
use proptest::prelude::*;

use crate::local_network_properties::link_message_samples as link_samples;
use crate::runner_bridge_properties::placed_devices::{
    build_client_in, put_into, workspace_numbers,
};
use crate::support::file_reader_samples::{
    READER_KEY, ReaderShape, build_device, reader_shape,
};
use crate::support::test_device::fail;

const RUNNER_SEED: u8 = 201;
const STRANGER_KEY: [u8; 32] = [43; 32];

fn build_terminal_pair(
    runner_numbers: &BTreeSet<u128>,
    client_numbers: &BTreeSet<u128>,
    client_seed: u8,
) -> Result<[Device; 2], TestCaseError> {
    let client = build_client_in(client_numbers, client_seed)?;
    let runner =
        build_device(runner_shape(false), RUNNER_SEED).map_err(fail)?;
    Ok([put_into(runner, runner_numbers), client])
}

fn runner_shape(revoked: bool) -> ReaderShape {
    ReaderShape {
        role: DeviceRole::Runner,
        revoked,
        in_workspace: true,
        signs_address: false,
    }
}

proptest! {
    #[test]
    fn test_check_terminal_peer_property_admits_only_trusted_clients(
        shape in reader_shape(),
        seed in 1_u8..200,
        is_runner_revoked in any::<bool>(),
    ) {
        let client = build_device(shape, seed).map_err(fail)?;
        let runner = build_device(runner_shape(is_runner_revoked), RUNNER_SEED)
            .map_err(fail)?;
        let runner_id = runner.id.clone();
        let client_id = client.id.clone();
        let devices = [runner, client];

        let peer_verdict =
            check_terminal_peer(&devices, &runner_id, &READER_KEY);
        let client_verdict =
            check_terminal_client(&devices, &runner_id, &client_id);

        let is_client = shape.role != DeviceRole::Runner
            && !shape.revoked
            && shape.in_workspace
            && !is_runner_revoked;
        prop_assert_eq!(client_verdict.is_ok(), is_client);
        prop_assert_eq!(
            peer_verdict.is_ok(),
            is_client && shape.signs_address,
        );
    }

    #[test]
    fn test_check_terminal_peer_property_refuses_unknown_keys(
        shape in reader_shape(),
        seed in 1_u8..200,
    ) {
        let client = build_device(shape, seed).map_err(fail)?;
        let runner =
            build_device(runner_shape(false), RUNNER_SEED).map_err(fail)?;
        let runner_id = runner.id.clone();

        let verdict =
            check_terminal_peer(&[runner, client], &runner_id, &STRANGER_KEY);

        let is_refused =
            matches!(verdict, Err(NodeError::UntrustedTerminalClient));
        prop_assert!(is_refused);
    }

    #[test]
    fn test_check_terminal_peer_property_needs_every_workspace_of_the_runner(
        runner_numbers in workspace_numbers(),
        client_numbers in workspace_numbers(),
        seed in 1_u8..200,
    ) {
        let devices =
            build_terminal_pair(&runner_numbers, &client_numbers, seed)?;
        let [runner, _client] = &devices;

        let verdict = check_terminal_peer(&devices, &runner.id, &READER_KEY);

        let shares_all = runner_numbers.is_subset(&client_numbers);
        let may_open = !runner_numbers.is_empty() && shares_all;
        prop_assert_eq!(verdict.is_ok(), may_open);
    }

    #[test]
    fn test_check_terminal_peer_property_no_workspace_means_no_terminal(
        client_numbers in workspace_numbers(),
        seed in 1_u8..200,
    ) {
        let no_workspace = BTreeSet::new();
        let devices =
            build_terminal_pair(&no_workspace, &client_numbers, seed)?;
        let [runner, client] = &devices;

        let peer_verdict =
            check_terminal_peer(&devices, &runner.id, &READER_KEY);
        let client_verdict =
            check_terminal_client(&devices, &runner.id, &client.id);

        prop_assert!(peer_verdict.is_err());
        prop_assert!(client_verdict.is_err());
    }

    #[test]
    fn test_check_terminal_size_property_allows_only_bounded_sizes(
        size in link_samples::terminal_size_strategy(),
    ) {
        let sides = 1..=LARGEST_TERMINAL_SIDE;
        let is_bounded =
            sides.contains(&size.columns) && sides.contains(&size.rows);

        prop_assert_eq!(check_terminal_size(size).is_ok(), is_bounded);
    }
}
