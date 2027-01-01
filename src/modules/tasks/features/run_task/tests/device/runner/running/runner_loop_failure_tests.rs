use std::fs;

use proptest::collection::vec;
use proptest::prelude::*;

use crate::run_task::device::runner::running::runner_loop_runs::{
    CountingExecutor, StopCondition, list_run_ids, prepare_queued_runs,
    queued_assignments, run_loop_with,
};
use crate::support::runner::fake_agent::{
    local_configuration, prepare_agent_folders,
};
use crate::support::runner::fake_server::FakeServer;
use crate::support::runner::server_refusals::{ServerCall, ServerRefusals};
use crate::support::runner::support::to_case_error;

const FAILURE_CASES: u32 = 6;
const MOST_SLOTS: u32 = 3;
const MOST_RUNS: usize = 12;
const MOST_REFUSED_CALLS: usize = 6;

fn any_loop_call() -> impl Strategy<Value = ServerCall> {
    prop_oneof![Just(ServerCall::Heartbeat), Just(ServerCall::Claim)]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(FAILURE_CASES))]

    #[test]
    fn test_run_runner_loop_property_refused_calls_never_lose_a_run(
        call in any_loop_call(),
        refused_count in 1..=MOST_REFUSED_CALLS,
        slot_capacity in 1..=MOST_SLOTS,
        queued_count in 1..=MOST_RUNS,
    ) {
        let queued = prepare_queued_runs(slot_capacity, queued_count)
            .map_err(to_case_error)?;
        let refusals = ServerRefusals::of_first_calls(call, refused_count);
        let server =
            FakeServer::with_queue(queued.assignments).refusing(refusals);

        let result = run_loop_with(
            &queued.configuration,
            server,
            CountingExecutor::default(),
            StopCondition::ExecutedRunCount(queued_count),
        )
        .map_err(to_case_error)?;

        prop_assert_eq!(result.executed_run_ids, queued.run_ids);
    }

    #[test]
    fn test_run_runner_loop_property_no_work_before_the_server_heard_of_it(
        refused_count in 0..=MOST_REFUSED_CALLS,
        slot_capacity in 1..=MOST_SLOTS,
        queued_count in 1..=MOST_RUNS,
    ) {
        let queued = prepare_queued_runs(slot_capacity, queued_count)
            .map_err(to_case_error)?;
        let call = ServerCall::Heartbeat;
        let refusals = ServerRefusals::of_first_calls(call, refused_count);
        let server =
            FakeServer::with_queue(queued.assignments).refusing(refusals);

        let result = run_loop_with(
            &queued.configuration,
            server,
            CountingExecutor::default(),
            StopCondition::ExecutedRunCount(queued_count),
        )
        .map_err(to_case_error)?;

        let first_call = result.server.refusals.first_accepted_call();
        prop_assert_eq!(first_call, Some(call));
        prop_assert_eq!(result.executed_run_ids, queued.run_ids);
    }

    #[test]
    fn test_run_runner_loop_property_a_crashed_run_frees_its_slot(
        crashes in vec(any::<bool>(), 1..=MOST_RUNS),
        slot_capacity in 1..=MOST_SLOTS,
    ) {
        let folders = prepare_agent_folders().map_err(to_case_error)?;
        let configuration = local_configuration(&folders, slot_capacity)
            .map_err(to_case_error)?;
        let queued_count = crashes.len();
        let assignments =
            queued_assignments(queued_count).map_err(to_case_error)?;
        let (crashing, healthy): (Vec<_>, Vec<_>) =
            list_run_ids(&assignments)
                .into_iter()
                .zip(crashes)
                .partition(|(_run_id, is_crashing)| *is_crashing);
        let crashing_ids =
            crashing.into_iter().map(|(run_id, _)| run_id).collect();
        let healthy_ids: Vec<_> =
            healthy.into_iter().map(|(run_id, _)| run_id).collect();

        let result = run_loop_with(
            &configuration,
            FakeServer::with_queue(assignments),
            CountingExecutor::crashing_on(crashing_ids),
            StopCondition::EndedRunCount(queued_count),
        )
        .map_err(to_case_error)?;

        prop_assert_eq!(result.server.queued_count(), 0);
        prop_assert_eq!(result.executed_run_ids, healthy_ids);
    }

    #[test]
    fn test_run_runner_loop_property_an_unreadable_cache_stops_no_run(
        content in "[a-z]{0,20}",
        queued_count in 1..=MOST_RUNS,
    ) {
        let queued =
            prepare_queued_runs(1, queued_count).map_err(to_case_error)?;
        fs::write(&queued.folders.cache_root, &content)?;

        let result = run_loop_with(
            &queued.configuration,
            FakeServer::with_queue(queued.assignments),
            CountingExecutor::default(),
            StopCondition::ExecutedRunCount(queued_count),
        )
        .map_err(to_case_error)?;

        prop_assert_eq!(result.executed_run_ids, queued.run_ids);
        for heartbeat in result.server.heartbeats() {
            prop_assert!(heartbeat.cached_repositories.is_empty());
        }
        let kept_content = fs::read_to_string(&queued.folders.cache_root)?;
        prop_assert_eq!(kept_content, content);
    }
}
