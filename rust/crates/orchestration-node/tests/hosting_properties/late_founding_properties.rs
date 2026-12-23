use std::path::Path;
use std::thread;
use std::time::Duration;

use proptest::prelude::*;
use serde_json::Value;
use tempfile::TempDir;

use crate::hosting_properties::group_reading::load_group_saved_in;
use crate::hosting_properties::hosting_desk::{
    heavy_cases, hosting_configuration, keep_data_in_target,
};
use crate::support::hosting_steps::{
    build_hosted_account_command, pick_free_port,
};
use crate::support::node_process::{
    EnvironmentVariable, NodeProcess, ProcessSetup,
};
use crate::support::test_device::{
    UNREACHABLE_SERVER_ADDRESS, describe, fail,
};

const PROXY_VARIABLE: &str = "HTTP_PROXY";
const FOUNDING_TERM_NUMBER: u64 = 1;
const KEEPER_ROUND: Duration = Duration::from_secs(7);

fn try_to_host(
    configuration: &Value,
    environment: &[EnvironmentVariable],
    quiet_period: Duration,
) -> Result<Value, String> {
    let process = NodeProcess::start(&ProcessSetup {
        configuration,
        environment,
    })?;
    thread::sleep(quiet_period);
    process.run(&build_hosted_account_command())
}

fn configure_host(data_directory: &Path) -> Result<Value, String> {
    let port = pick_free_port()?;
    Ok(hosting_configuration(data_directory, port))
}

proptest! {
    #![proptest_config(heavy_cases(1))]

    #[test]
    fn test_found_group_if_missing_property_a_late_account_founds_its_group(
        failed_attempts in 1_usize..3,
    ) {
        keep_data_in_target().map_err(fail)?;
        let data_directory = TempDir::new().map_err(describe).map_err(fail)?;
        let configuration =
            configure_host(data_directory.path()).map_err(fail)?;
        let dead_proxy =
            [(PROXY_VARIABLE, UNREACHABLE_SERVER_ADDRESS.to_owned())];

        for _ in 0..failed_attempts {
            let refused = try_to_host(
                &configuration,
                &dead_proxy,
                Duration::ZERO,
            );
            prop_assert!(refused.is_err(), "{refused:?}");
        }
        let account = try_to_host(&configuration, &[], KEEPER_ROUND);
        prop_assert!(account.is_ok(), "{account:?}");

        let saved = load_group_saved_in(data_directory.path())?;
        let term_number = saved.term.map(|term| term.number);
        prop_assert_eq!(term_number, Some(FOUNDING_TERM_NUMBER));
        prop_assert_eq!(saved.members.len(), 1);
    }
}
