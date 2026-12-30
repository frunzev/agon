use agon_modules::devices::NodeError;
use proptest::prelude::*;
use tempfile::TempDir;

use crate::machine_setup_run_properties::setup_request::{
    machine_strategy, write_setup_arguments,
};
use crate::machine_setup_run_properties::setup_run::{
    FinishedSetup, SetupRun,
};
use crate::support::pairing_code_samples::displayed_code_strategy;
use crate::support::property_failure::fail;
use crate::support::test_device::{TestDevice, UNREACHABLE_SERVER_ADDRESS};
use crate::support::test_server::TestServer;

const REFUSAL_CASES: u32 = 2;
const FAILURE_START: &str = "setup failed: ";
const UNREADABLE_START: &str =
    "setup failed: the node configuration cannot be read: ";
const REFUSED_CODE_START: &str = "setup failed: the app server answered 4";
const CONFIGURATION_PATH_POSITION: usize = 1;
const REQUIRED_OPTION_COUNT: usize = 4;

fn run_setup(arguments: &[String]) -> Result<FinishedSetup, TestCaseError> {
    let setup = SetupRun::start(arguments).map_err(fail)?;
    setup.finish().map_err(fail)
}

fn check_refusal(
    finished: &FinishedSetup,
    problem_start: &str,
) -> Result<(), TestCaseError> {
    prop_assert!(!finished.succeeded, "{:?}", finished);
    prop_assert_eq!(&finished.shown_text, "");
    let has_problem = finished.problem_text.starts_with(problem_start);
    prop_assert!(has_problem, "{:?}", finished);
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(REFUSAL_CASES))]

    #[test]
    fn test_set_up_machine_property_a_missing_option_is_refused(
        machine in machine_strategy(),
        code in displayed_code_strategy(),
        left_out_option in 0..REQUIRED_OPTION_COUNT,
    ) {
        let data_directory = TempDir::new().map_err(fail)?;
        let mut arguments = write_setup_arguments(
            &data_directory,
            &machine,
            UNREACHABLE_SERVER_ADDRESS,
            &code,
        )
        .map_err(fail)?;
        let flag_position = left_out_option * 2;
        arguments.drain(flag_position..flag_position + 2);

        check_refusal(&run_setup(&arguments)?, FAILURE_START)?;
    }

    #[test]
    fn test_set_up_machine_property_a_missing_configuration_is_refused(
        machine in machine_strategy(),
        code in displayed_code_strategy(),
        missing_name in "[a-z]{3,8}\\.json",
    ) {
        let data_directory = TempDir::new().map_err(fail)?;
        let mut arguments = write_setup_arguments(
            &data_directory,
            &machine,
            UNREACHABLE_SERVER_ADDRESS,
            &code,
        )
        .map_err(fail)?;
        let missing_path = data_directory.path().join(missing_name);
        arguments[CONFIGURATION_PATH_POSITION] =
            missing_path.display().to_string();

        check_refusal(&run_setup(&arguments)?, UNREADABLE_START)?;
    }

    #[test]
    fn test_set_up_machine_property_a_code_nobody_shows_is_refused(
        machine in machine_strategy(),
        code in displayed_code_strategy(),
    ) {
        let server = TestServer::start().map_err(fail)?;
        let data_directory = TempDir::new().map_err(fail)?;
        let arguments = write_setup_arguments(
            &data_directory,
            &machine,
            &server.address,
            &code,
        )
        .map_err(fail)?;

        check_refusal(&run_setup(&arguments)?, REFUSED_CODE_START)?;
    }

    #[test]
    fn test_set_up_machine_property_an_open_data_folder_is_refused(
        machine in machine_strategy(),
        code in displayed_code_strategy(),
    ) {
        let device = TestDevice::start().map_err(fail)?;
        let arguments = write_setup_arguments(
            &device.data_directory,
            &machine,
            UNREACHABLE_SERVER_ADDRESS,
            &code,
        )
        .map_err(fail)?;

        let refusal = format!("{FAILURE_START}{}", NodeError::DataFolderInUse);
        check_refusal(&run_setup(&arguments)?, &refusal)?;
    }
}
