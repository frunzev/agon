use agon_modules::tasks::{ClaimRequest, RunnerServer};
use proptest::prelude::*;
use serde_json::json;

use crate::device::runner_launch_properties::server_desk::{
    DETAILS_PATTERN, SERVER_CASES,
};
use crate::support::command_builders::prepare_workspace;
use crate::support::error_description::describe;
use crate::support::node_runtime_properties::separate_runner::pair_separate_runner;
use crate::support::property_failure::fail;
use crate::support::runner_access::{
    NO_RUN_GIVEN, sample_heartbeat, started_task_command, test_runtime,
};

fn claim_with_the_account_from_before(
    details: &str,
) -> Result<String, String> {
    let prepared = prepare_workspace()?;
    let runner = pair_separate_runner(&prepared)?;
    let files = runner.device.open_files()?;
    let account = files.load_account().map_err(describe)?;
    let account_before = account.ok_or("the runner has no account")?;
    for command in ["remove_device_from_workspace", "add_device_to_workspace"]
    {
        prepared.device.run(&json!({
            "command": command,
            "workspace_id": prepared.workspace_id,
            "device_id": runner.identity.device_id(),
        }))?;
    }
    let runtime = test_runtime()?;
    runtime
        .block_on(runner.server.send_heartbeat(&sample_heartbeat()))
        .map_err(describe)?;
    prepared
        .device
        .run(&started_task_command(&prepared, details))?;

    files.save_account(&account_before).map_err(describe)?;
    let claim = ClaimRequest::default();
    let claimed = runtime
        .block_on(runner.server.claim_next_run(&claim))
        .map_err(describe)?;
    let assignment = claimed.assignment.ok_or(NO_RUN_GIVEN)?;
    Ok(assignment.task.details)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(SERVER_CASES))]

    #[test]
    fn test_claim_property_a_run_under_a_newer_key_waits_for_that_key(
        details in DETAILS_PATTERN,
    ) {
        let claimed =
            claim_with_the_account_from_before(&details).map_err(fail)?;

        prop_assert_eq!(claimed, details);
    }
}
