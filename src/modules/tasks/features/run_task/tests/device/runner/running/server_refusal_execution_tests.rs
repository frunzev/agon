use std::time::{Duration, Instant};

use agon_modules::tasks::{RunEvent, RunOutcome};
use agon_shared::policies::ApprovalPolicy;
use proptest::prelude::*;

use crate::support::runner::approval_strategies::any_policy;
use crate::support::runner::claude_runs::ClaudeScenario;
use crate::support::runner::event_queries::{
    chat_texts, failure_reasons, step_results,
};
use crate::support::runner::fake_agent::{has_agent_records, read_calls};
use crate::support::runner::fake_server::FakeServer;
use crate::support::runner::server_refusals::{
    ServerCall, ServerRefusals, refuse,
};
use crate::support::runner::server_rules::CancellationRule;
use crate::support::runner::support::to_case_error;

const REFUSAL_CASES: u32 = 4;
const MOST_REFUSED_CALLS: usize = 4;
const WAITING_TITLE: &str = "long-job\nplease-wait";
const WAITING_LOG: &str = "started";
const STOP_LIMIT: Duration = Duration::from_secs(10);
const WORKING_TITLE: &str = "long-job\nplease-work";
const WORKING_REPLY: &str = "working on long-job";
const STOP_MESSAGE: &str = "lets-stop";
const STOP_REPLY: &str = "finished lets-stop";

fn is_log_line(event: &RunEvent) -> bool {
    matches!(event, RunEvent::LogAppended { .. })
}

fn is_branch_report(event: &RunEvent) -> bool {
    matches!(event, RunEvent::WorktreeCreated { .. })
}

fn server_refusing(refusals: ServerRefusals) -> FakeServer {
    FakeServer::with_queue(Vec::new()).refusing(refusals)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(REFUSAL_CASES))]

    #[test]
    fn test_execute_property_refused_output_stops_the_agent_and_fails(
        approval_policy in any_policy(),
    ) {
        let scenario =
            ClaudeScenario::in_project(WAITING_TITLE, approval_policy)
                .map_err(to_case_error)?;
        let server = server_refusing(ServerRefusals::of_events(is_log_line));
        let started_at = Instant::now();

        let run = scenario.run_on(server).map_err(to_case_error)?;

        prop_assert!(started_at.elapsed() < STOP_LIMIT);
        prop_assert_eq!(run.outcome, RunOutcome::Failed);
        prop_assert_eq!(failure_reasons(&run.events), [refuse().to_string()]);
        prop_assert!(step_results(&run.events).is_empty());
    }

    #[test]
    fn test_execute_property_a_refused_branch_report_never_starts_the_agent(
        title in "[a-z]{1,12}",
        is_in_workspace in any::<bool>(),
        approval_policy in any_policy(),
    ) {
        let prepared = if is_in_workspace {
            ClaudeScenario::in_workspace(&title, approval_policy)
        } else {
            ClaudeScenario::in_project(&title, approval_policy)
        };
        let scenario = prepared.map_err(to_case_error)?;
        let refusals = ServerRefusals::of_events(is_branch_report);

        let run = scenario
            .run_on(server_refusing(refusals))
            .map_err(to_case_error)?;

        let has_records =
            has_agent_records(&scenario.folders).map_err(to_case_error)?;
        let task_folder = scenario.task_folder().map_err(to_case_error)?;
        prop_assert_eq!(run.outcome, RunOutcome::Failed);
        prop_assert_eq!(failure_reasons(&run.events), [refuse().to_string()]);
        prop_assert!(!has_records);
        prop_assert_eq!(task_folder.exists(), !is_in_workspace);
    }

    #[test]
    fn test_execute_property_an_unreachable_server_still_ends_the_run(
        title in "[a-z]{1,12}",
        approval_policy in any_policy(),
    ) {
        let scenario = ClaudeScenario::in_project(&title, approval_policy)
            .map_err(to_case_error)?;
        let refusals = ServerRefusals::of_events(|_event| true);

        let run = scenario
            .run_on(server_refusing(refusals))
            .map_err(to_case_error)?;

        let has_records =
            has_agent_records(&scenario.folders).map_err(to_case_error)?;
        prop_assert_eq!(run.outcome, RunOutcome::Failed);
        prop_assert!(run.events.is_empty());
        prop_assert!(!has_records);
    }

    #[test]
    fn test_execute_property_refused_checks_only_delay_the_cancellation(
        refused_count in 1..=MOST_REFUSED_CALLS,
        approval_policy in any_policy(),
    ) {
        let scenario =
            ClaudeScenario::in_project(WAITING_TITLE, approval_policy)
                .map_err(to_case_error)?;
        let rule = CancellationRule::WhenLogContains(WAITING_LOG.to_owned());
        let refusals = ServerRefusals::of_first_calls(
            ServerCall::CancellationCheck,
            refused_count,
        );
        let started_at = Instant::now();

        let run = scenario
            .run_on(server_refusing(refusals).cancelling(rule))
            .map_err(to_case_error)?;

        prop_assert!(started_at.elapsed() < STOP_LIMIT);
        prop_assert_eq!(run.outcome, RunOutcome::Cancelled);
        prop_assert!(failure_reasons(&run.events).is_empty());
    }

    #[test]
    fn test_execute_property_refused_reads_only_delay_the_users_message(
        refused_count in 1..=MOST_REFUSED_CALLS,
    ) {
        let approval_policy = ApprovalPolicy::AskBeforeRiskyActions;
        let scenario =
            ClaudeScenario::in_project(WORKING_TITLE, approval_policy)
                .map_err(to_case_error)?;
        let refusals = ServerRefusals::of_first_calls(
            ServerCall::MessageReading,
            refused_count,
        );
        let server = server_refusing(refusals)
            .with_user_messages_once_logged(WORKING_REPLY, &[STOP_MESSAGE]);

        let run = scenario.run_on(server).map_err(to_case_error)?;

        let calls = read_calls(&scenario.folders).map_err(to_case_error)?;
        let chat = chat_texts(&run.events);
        prop_assert_eq!(run.outcome, RunOutcome::Finished);
        prop_assert_eq!(calls, ["long-job none", "lets-stop same-process"]);
        prop_assert_eq!(chat.last().map(String::as_str), Some(STOP_REPLY));
    }
}
