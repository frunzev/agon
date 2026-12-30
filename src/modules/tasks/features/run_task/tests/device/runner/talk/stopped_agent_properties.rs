use std::collections::BTreeSet;
use std::time::Duration;

use agon_modules::tasks::RunOutcome;
use proptest::prelude::*;

use crate::run_task::device::runner::running::runner_loop_runs::{
    CountingExecutor, StopCondition, run_loop_with,
};
use crate::support::runner::approval_strategies::any_policy;
use crate::support::runner::assignments::claude_assignment;
use crate::support::runner::claude_runs::ClaudeScenario;
use crate::support::runner::event_queries::failure_reasons;
use crate::support::runner::executor_support::{RUN_NUMBER, STEP_NAME};
use crate::support::runner::fake_agent::{
    local_configuration, prepare_agent_folders, read_calls,
};
use crate::support::runner::fake_server::FakeServer;
use crate::support::runner::server_rules::CancellationRule;
use crate::support::runner::support::to_case_error;

const STOPPED_CASES: u32 = 4;
const TITLE: &str = "long-job";
const REPLY: &str = "finished long-job";
const NO_SECOND_CHECK: Duration = Duration::from_secs(3_600);

proptest! {
    #![proptest_config(ProptestConfig::with_cases(STOPPED_CASES))]

    #[test]
    fn test_describe_claim_property_no_step_has_two_agents_at_once(
        slot_capacity in 2_u32..5,
        turn_count in 2_usize..6,
        is_crashing in any::<bool>(),
    ) {
        let folders = prepare_agent_folders().map_err(to_case_error)?;
        let configuration = local_configuration(&folders, slot_capacity)
            .map_err(to_case_error)?;
        let assignment =
            claude_assignment(RUN_NUMBER, TITLE).map_err(to_case_error)?;
        let mut crashing_run_ids = BTreeSet::new();
        if is_crashing {
            crashing_run_ids.insert(assignment.run.id);
        }

        let worked = run_loop_with(
            &configuration,
            FakeServer::with_queue(vec![assignment; turn_count]),
            CountingExecutor::crashing_on(crashing_run_ids),
            StopCondition::QueueEmptied,
        )
        .map_err(to_case_error)?;

        prop_assert_eq!(worked.peak_active, 1);
        prop_assert_eq!(worked.server.queued_count(), 0);
    }

    #[test]
    fn test_wait_until_cancelled_property_only_its_own_step_ends_an_agent(
        approval_policy in any_policy(),
        other_step in "[a-z]{1,12}",
        is_own_step in any::<bool>(),
    ) {
        let scenario = ClaudeScenario::in_project(TITLE, approval_policy)
            .map_err(to_case_error)?;
        let (stopped_step, expected_outcome) = if is_own_step {
            (STEP_NAME.to_owned(), RunOutcome::Cancelled)
        } else {
            (other_step, RunOutcome::Finished)
        };
        let rule = CancellationRule::WhenStepIs(stopped_step);
        let server = FakeServer::with_queue(Vec::new()).cancelling(rule);

        let run = scenario.run_on(server).map_err(to_case_error)?;

        prop_assert_eq!(run.outcome, expected_outcome);
    }

    #[test]
    fn test_answer_user_messages_property_a_stopped_agent_hears_nothing(
        approval_policy in any_policy(),
        message in "[a-z]{1,12}",
    ) {
        let mut scenario = ClaudeScenario::in_project(TITLE, approval_policy)
            .map_err(to_case_error)?;
        scenario.configuration.intervals.cancellation_check = NO_SECOND_CHECK;
        let rule = CancellationRule::WhenLogContains(REPLY.to_owned());
        let server = FakeServer::with_queue(Vec::new())
            .cancelling(rule)
            .with_user_messages_once_logged(REPLY, &[&message]);

        let run = scenario.run_on(server).map_err(to_case_error)?;

        let calls = read_calls(&scenario.folders).map_err(to_case_error)?;
        prop_assert_eq!(run.outcome, RunOutcome::Cancelled);
        prop_assert_eq!(calls, ["long-job none"]);
        prop_assert!(failure_reasons(&run.events).is_empty());
    }
}
