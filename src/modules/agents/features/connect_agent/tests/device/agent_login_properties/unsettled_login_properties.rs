use std::fs;

use agon_modules::agents::AgentKind;
use proptest::prelude::*;

use crate::connect_agent::device::agent_login_properties::made_up_folders::MadeUpFolders;
use crate::support::agent_login_properties::login_steps::LOGIN_CASES;
use crate::support::login_runner::{LOGIN_FIXTURES, SYSTEM_SEARCH_PATH};
use crate::support::node_process::{NodeProcess, ProcessSetup};
use crate::support::property_failure::fail;
use crate::support::runner_launch_properties::engine_desk::{
    local_sandbox, runner_settings,
};
use crate::support::runtime_configuration::configure_runtime_node;

const SEARCH_PATH_VARIABLE: &str = "PATH";
const MARK_ENDING: &str = "login-unfinished";

fn start_and_stop_node(made_up: &MadeUpFolders) -> Result<bool, String> {
    let search_path = format!("{LOGIN_FIXTURES}:{SYSTEM_SEARCH_PATH}");
    let mut configuration = configure_runtime_node(made_up.data_path());
    configuration["runner"] = runner_settings(&local_sandbox(), &[]);
    let node = NodeProcess::start(&ProcessSetup {
        configuration: &configuration,
        environment: &[(SEARCH_PATH_VARIABLE, search_path)],
    })?;
    node.stop()
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(LOGIN_CASES))]

    #[test]
    fn test_settle_left_logins_property_a_blocked_folder_stops_no_start(
        blocking_text in "[a-z]{0,20}",
    ) {
        let made_up = MadeUpFolders::new()?;
        made_up.block_with(&blocking_text)?;

        let has_ended_well = start_and_stop_node(&made_up).map_err(fail)?;

        prop_assert!(has_ended_well);
    }

    #[test]
    fn test_settle_left_logins_property_a_stuck_login_stays_hidden(
        number in 2_u32..200,
    ) {
        let made_up = MadeUpFolders::new()?;
        let left = made_up.start_login(AgentKind::Codex, number)?;
        let mark = made_up.locate(left).with_extension(MARK_ENDING);
        fs::remove_file(&mark).map_err(fail)?;
        fs::create_dir(&mark).map_err(fail)?;

        let has_ended_well = start_and_stop_node(&made_up).map_err(fail)?;

        prop_assert!(has_ended_well);
        prop_assert!(!made_up.locate(left).exists());
        prop_assert!(made_up.list()?.is_empty());
        let unfinished = made_up.folders.list_unfinished().map_err(fail)?;
        prop_assert_eq!(unfinished, vec![left]);
    }
}
