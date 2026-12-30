use agon_modules::tasks::KeepAwakeGuard;

use crate::run_task::device::runner::running::runner_loop_runs::{
    StopCondition, list_run_ids, queued_assignments, run_loop_until,
};
use crate::support::restricted_rerun::denied_power_control::rerun_without_power_control;
use crate::support::restricted_rerun::is_restricted;
use crate::support::runner::fake_agent::{
    local_configuration, prepare_agent_folders,
};
use crate::support::runner::support::TestResult;

const TEST_NAME: &str = "run_task::device::runner::running::runner_loop_power_tests::\
    test_run_runner_loop_property_runs_go_on_if_the_mac_may_sleep";
const MOST_RUNS: usize = 4;

#[test]
fn test_run_runner_loop_property_runs_go_on_if_the_mac_may_sleep()
-> TestResult<()> {
    if !is_restricted() {
        return rerun_without_power_control(TEST_NAME);
    }
    assert!(KeepAwakeGuard::acquire().is_err());
    let folders = prepare_agent_folders()?;
    let configuration = local_configuration(&folders, 1)?;

    for queued_count in 1..=MOST_RUNS {
        let assignments = queued_assignments(queued_count)?;
        let queued_ids = list_run_ids(&assignments);
        let condition = StopCondition::ExecutedRunCount(queued_count);

        let result = run_loop_until(&configuration, assignments, condition)?;

        assert_eq!(result.executed_run_ids, queued_ids);
    }
    Ok(())
}
