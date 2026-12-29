use std::sync::Arc;

use orchestration_api::work::HeartbeatRequest;
use orchestration_core::task::TaskPlace;
use orchestration_hub::cached_clones::cached_clone_folder;
use orchestration_runner::runner_configuration::{
    ConfigurationProblem, RunnerConfiguration,
};
use orchestration_runner::runner_loop::{RunnerError, run_runner_loop};
use proptest::prelude::*;

use crate::fake_agent::{
    RUNNER_LABEL, local_configuration, prepare_agent_folders,
};
use crate::fake_server::FakeServer;
use crate::runner_loop_runs::{
    CountingExecutor, StopCondition, prepare_queued_runs, run_loop_until,
};
use crate::support::{TestResult, to_case_error};

fn read_first_heartbeat(
    configuration: &RunnerConfiguration,
) -> TestResult<HeartbeatRequest> {
    let condition = StopCondition::FirstHeartbeatSent;
    let result = run_loop_until(configuration, Vec::new(), condition)?;
    let first = result.server.heartbeats().into_iter().next();
    Ok(first.ok_or("no heartbeat was sent")?)
}

#[test]
fn sends_a_heartbeat_with_its_labels_as_it_starts() -> TestResult<()> {
    let folders = prepare_agent_folders()?;
    let configuration = local_configuration(&folders, 3)?;

    let first = read_first_heartbeat(&configuration)?;

    assert_eq!(first.labels, vec![RUNNER_LABEL.to_string()]);
    assert_eq!(first.slots_total, 3);
    assert_eq!(first.slots_busy, 0);
    Ok(())
}

#[test]
fn names_the_cached_repositories_in_its_heartbeat() -> TestResult<()> {
    let folders = prepare_agent_folders()?;
    let configuration = local_configuration(&folders, 1)?;
    let address = "github.com/acme/app";
    let clone = cached_clone_folder(&folders.cache_root, address);
    std::fs::create_dir_all(clone.join(".git"))?;

    let first = read_first_heartbeat(&configuration)?;

    assert_eq!(first.cached_repositories, [address]);
    Ok(())
}

#[test]
fn refuses_to_start_without_slots() -> TestResult<()> {
    let folders = prepare_agent_folders()?;
    let configuration = local_configuration(&folders, 0)?;

    let condition = StopCondition::FirstHeartbeatSent;

    let started = run_loop_until(&configuration, Vec::new(), condition);

    let problem = started.err().ok_or("the loop started")?;
    let runner_problem = problem.downcast_ref::<RunnerError>();
    assert!(matches!(
        runner_problem,
        Some(RunnerError::Configuration(ConfigurationProblem::NoSlots))
    ));
    Ok(())
}

#[test]
fn runs_as_a_sendable_future() -> TestResult<()> {
    let folders = prepare_agent_folders()?;
    let configuration = local_configuration(&folders, 1)?;
    let server = Arc::new(FakeServer::with_queue(Vec::new()));
    let executor = Arc::new(CountingExecutor::default());

    let runner_loop =
        run_runner_loop(server, executor, &configuration, async {});

    require_sendable(&runner_loop);
    Ok(())
}

fn require_sendable<T: Send>(_value: &T) {}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(6))]

    #[test]
    fn test_run_runner_loop_property_its_end_ends_every_run(
        slot_capacity in 1_u32..5,
        queued_count in 1_usize..14,
    ) {
        let queued = prepare_queued_runs(slot_capacity, queued_count)
            .map_err(to_case_error)?;

        let condition = StopCondition::FirstRunStarted;

        let result = run_loop_until(
            &queued.configuration,
            queued.assignments,
            condition,
        )
        .map_err(to_case_error)?;

        prop_assert!(result.peak_active > 0);
        prop_assert_eq!(result.left_active, 0);
        prop_assert!(result.executed_run_ids.is_empty());
    }

    #[test]
    fn test_run_runner_loop_property_chats_start_beside_full_slots(
        slot_capacity in 1_u32..4,
        waiting_count in 0_usize..3,
        chat_count in 1_usize..4,
    ) {
        let capacity = usize::try_from(slot_capacity).map_err(to_case_error)?;
        let task_count = capacity + waiting_count;
        let queued_count = task_count + chat_count;
        let mut queued = prepare_queued_runs(slot_capacity, queued_count)
            .map_err(to_case_error)?;
        for assignment in &mut queued.assignments[task_count..] {
            assignment.task.place = TaskPlace::InWorkspace {
                workspace_id: assignment.workspace_id,
            };
        }

        let result = run_loop_until(
            &queued.configuration,
            queued.assignments,
            StopCondition::EndedRunCount(queued_count),
        )
        .map_err(to_case_error)?;

        prop_assert_eq!(result.peak_active, capacity + chat_count);
        for heartbeat in result.server.heartbeats() {
            prop_assert!(heartbeat.slots_busy <= heartbeat.slots_total);
        }
    }

    #[test]
    fn test_run_runner_loop_property_never_exceeds_its_slot_capacity(
        slot_capacity in 1_u32..5,
        queued_count in 0_usize..14,
    ) {
        let queued = prepare_queued_runs(slot_capacity, queued_count)
            .map_err(to_case_error)?;

        let condition = StopCondition::ExecutedRunCount(queued_count);

        let result = run_loop_until(
            &queued.configuration,
            queued.assignments,
            condition,
        )
        .map_err(to_case_error)?;

        let capacity = usize::try_from(slot_capacity).map_err(to_case_error)?;
        prop_assert!(result.peak_active <= capacity);
        prop_assert_eq!(result.peak_active, capacity.min(queued_count));
        prop_assert_eq!(&result.executed_run_ids, &queued.run_ids);
        for heartbeat in result.server.heartbeats() {
            prop_assert!(heartbeat.slots_busy <= heartbeat.slots_total);
            prop_assert_eq!(heartbeat.slots_total, slot_capacity);
        }
    }
}
