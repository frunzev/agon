use orchestration_core::device::DeviceRole;
use orchestration_node::node_error::NodeError;
use orchestration_node::runner_bridge::{
    check_file_reader, check_reader_access,
};
use proptest::prelude::*;

use crate::support::file_reader_samples::{
    ADDRESS, READER_KEY, RUNNER_SEED, RUNNER_SHAPE, ReaderShape, build_device,
    project, reader_shape, reference,
};
use crate::support::test_device::fail;

const TRUSTED_READER: ReaderShape = ReaderShape {
    role: DeviceRole::Client,
    ..RUNNER_SHAPE
};

proptest! {
    #[test]
    fn test_check_file_reader_property_the_runner_must_be_in_the_workspace(
        reader_shape in reader_shape(),
        runner_shape in reader_shape(),
        seed in 1_u8..200,
    ) {
        let runner_shape = ReaderShape {
            role: DeviceRole::Runner,
            ..runner_shape
        };
        let reader = build_device(reader_shape, seed).map_err(fail)?;
        let runner = build_device(runner_shape, RUNNER_SEED).map_err(fail)?;
        let runner_id = runner.id.clone();

        let verdict = check_file_reader(
            &[reader, runner],
            &runner_id,
            &[project()],
            &READER_KEY,
            &reference(ADDRESS),
        );

        let is_trusted_reader = reader_shape.role != DeviceRole::Runner
            && !reader_shape.revoked
            && reader_shape.in_workspace
            && reader_shape.signs_address;
        let is_expected = is_trusted_reader && runner_shape.in_workspace;
        prop_assert_eq!(verdict.is_ok(), is_expected, "{:?}", verdict);
    }

    #[test]
    fn test_check_reader_access_property_a_foreign_runner_shows_nothing(
        address in prop_oneof![Just(ADDRESS.to_owned()), "[a-z./]{1,30}"],
        seed in 1_u8..200,
    ) {
        let foreign_shape = ReaderShape {
            in_workspace: false,
            ..RUNNER_SHAPE
        };
        let reader = build_device(TRUSTED_READER, seed).map_err(fail)?;
        let runner = build_device(foreign_shape, RUNNER_SEED).map_err(fail)?;

        let verdict = check_reader_access(
            &runner,
            &reader,
            &[project()],
            &reference(&address),
        );

        let is_refused =
            matches!(verdict, Err(NodeError::UntrustedFileReader));
        prop_assert!(is_refused, "{verdict:?}");
    }

    #[test]
    fn test_check_file_reader_property_an_unlisted_runner_shows_nothing(
        seed in 1_u8..200,
    ) {
        let reader = build_device(TRUSTED_READER, seed).map_err(fail)?;
        let runner = build_device(RUNNER_SHAPE, RUNNER_SEED).map_err(fail)?;

        let verdict = check_file_reader(
            &[reader],
            &runner.id,
            &[project()],
            &READER_KEY,
            &reference(ADDRESS),
        );

        let is_refused =
            matches!(verdict, Err(NodeError::UntrustedFileReader));
        prop_assert!(is_refused, "{verdict:?}");
    }
}
