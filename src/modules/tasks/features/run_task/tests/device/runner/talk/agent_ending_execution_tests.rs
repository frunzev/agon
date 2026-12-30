use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;

use agon_modules::tasks::RunOutcome;
use agon_shared::policies::ApprovalPolicy;
use proptest::prelude::*;
use tracing::subscriber::with_default;

use crate::run_task::device::runner::step::captured_log::CapturedLog;
use crate::support::runner::approval_strategies::{any_decision, any_policy};
use crate::support::runner::claude_runs::ClaudeScenario;
use crate::support::runner::event_queries::{
    chat_texts, failure_reasons, step_results,
};
use crate::support::runner::fake_agent::read_calls;
use crate::support::runner::fake_server::FakeServer;
use crate::support::runner::scripted_agent::ScriptedAgent;
use crate::support::runner::server_rules::ApprovalAnswer;
use crate::support::runner::support::to_case_error;

const ENDING_CASES: u32 = 4;
const SIGNAL_REASON_START: &str = "the agent was stopped by signal ";
const CLOSED_INPUT_REASON: &str =
    "the agent stopped reading what the runner sends it";
const ASKING_POLICY: ApprovalPolicy = ApprovalPolicy::AskBeforeRiskyActions;
const TURN_END_LOG: &str = "Finished";
const FAILING_MESSAGE: &str = "broken\nplease-fail";
const UNREMOVED_FOLDER_LOG: &str =
    "could not remove the folder of a finished draft";
const UNLOCKED_MODE: u32 = 0o755;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(ENDING_CASES))]

    #[test]
    fn test_execute_property_a_killed_agent_fails_naming_the_signal(
        name in "[a-z]{1,12}",
        approval_policy in any_policy(),
    ) {
        let title = format!("{name}\nplease-stop-itself");
        let scenario = ClaudeScenario::in_project(&title, approval_policy)
            .map_err(to_case_error)?;

        let run = scenario.run_quietly().map_err(to_case_error)?;

        let reasons = failure_reasons(&run.events);
        prop_assert_eq!(run.outcome, RunOutcome::Failed);
        prop_assert_eq!(reasons.len(), 1);
        prop_assert!(reasons[0].starts_with(SIGNAL_REASON_START));
        prop_assert!(step_results(&run.events).is_empty());
    }

    #[test]
    fn test_execute_property_a_failed_reply_fails_the_run(
        name in "[a-z]{1,12}",
        approval_policy in any_policy(),
    ) {
        let scenario = ClaudeScenario::in_project(&name, approval_policy)
            .map_err(to_case_error)?;
        let server = FakeServer::with_queue(Vec::new())
            .with_user_messages_once_logged(TURN_END_LOG, &[FAILING_MESSAGE]);

        let run = scenario.run_on(server).map_err(to_case_error)?;

        let calls = read_calls(&scenario.folders).map_err(to_case_error)?;
        let expected_calls =
            [format!("{name} none"), format!("broken session-{name}")];
        prop_assert_eq!(calls, expected_calls);
        prop_assert_eq!(run.outcome, RunOutcome::Failed);
        prop_assert_eq!(
            failure_reasons(&run.events),
            ["the agent exited with code 3"]
        );
        prop_assert!(step_results(&run.events).is_empty());
    }

    #[test]
    fn test_execute_property_an_answer_nobody_awaits_changes_nothing(
        name in "[a-z]{1,12}",
        request_id in "(interrupt|request)-[0-9]{1,3}",
    ) {
        let title = format!("{name}\nplease-answer-{request_id}");
        let scenario = ClaudeScenario::in_project(&title, ASKING_POLICY)
            .map_err(to_case_error)?;

        let run = scenario.run_quietly().map_err(to_case_error)?;

        prop_assert_eq!(run.outcome, RunOutcome::Finished);
        prop_assert_eq!(
            chat_texts(&run.events),
            [format!("finished {name}")]
        );
    }

    #[test]
    fn test_execute_property_a_request_after_the_turn_fails_the_run(
        name in "[a-z]{1,12}",
        decision in any_decision(),
    ) {
        let title = format!("{name}\nplease-finish-then-ask");
        let scenario = ClaudeScenario::in_project(&title, ASKING_POLICY)
            .map_err(to_case_error)?;
        let server = FakeServer::with_queue(Vec::new())
            .answering_approvals(ApprovalAnswer::Decide(decision));

        let run = scenario.run_on(server).map_err(to_case_error)?;

        prop_assert_eq!(run.approval_request_count, 1);
        prop_assert_eq!(run.outcome, RunOutcome::Failed);
        prop_assert_eq!(failure_reasons(&run.events), [CLOSED_INPUT_REASON]);
    }

    #[test]
    fn test_execute_property_a_silent_agent_leaves_no_result(
        name in "[a-z]{1,12}",
        approval_policy in any_policy(),
    ) {
        let title = format!("{name}\nplease-stay-silent");
        let scenario = ClaudeScenario::in_project(&title, approval_policy)
            .map_err(to_case_error)?;

        let run = scenario.run_quietly().map_err(to_case_error)?;

        prop_assert_eq!(run.outcome, RunOutcome::Finished);
        prop_assert!(chat_texts(&run.events).is_empty());
        prop_assert!(step_results(&run.events).is_empty());
        prop_assert_eq!(run.skill_proposal_count, 0);
    }

    #[test]
    fn test_execute_property_a_folder_the_agent_removed_is_no_failure(
        name in "[a-z]{1,12}",
        approval_policy in any_policy(),
    ) {
        let title = format!("{name}\nplease-remove-folder");
        let scenario = ClaudeScenario::in_workspace(&title, approval_policy)
            .map_err(to_case_error)?;

        let run = scenario.run_quietly().map_err(to_case_error)?;

        let task_folder = scenario.task_folder().map_err(to_case_error)?;
        prop_assert_eq!(run.outcome, RunOutcome::Finished);
        prop_assert!(failure_reasons(&run.events).is_empty());
        prop_assert!(!task_folder.exists());
    }

    #[test]
    fn test_remove_idle_task_folder_property_a_locked_folder_is_logged(
        name in "[a-z]{1,12}",
    ) {
        let scenario = ClaudeScenario::in_workspace(&name, ASKING_POLICY)
            .map_err(to_case_error)?;
        let task_folder = scenario.task_folder().map_err(to_case_error)?;
        let locked_folder = task_folder.join(&name);
        let mut agent =
            ScriptedAgent::following_steps(scenario).map_err(to_case_error)?;
        agent.read_prompt();
        agent.run_shell(&format!("mkdir {name} && touch {name}/{name}"));
        agent.run_shell(&format!("chmod 555 {name}"));
        agent.finish();
        let log = CapturedLog::default();

        let running = with_default(log.clone(), || agent.run_quietly());
        let is_kept = locked_folder.join(&name).exists();
        let unlocked = Permissions::from_mode(UNLOCKED_MODE);
        let unlocking = fs::set_permissions(&locked_folder, unlocked);

        let (outcome, events) = running.map_err(to_case_error)?;
        unlocking?;
        let lines = log.lines();
        let is_logged =
            lines.iter().any(|line| line.contains(UNREMOVED_FOLDER_LOG));
        prop_assert_eq!(outcome, RunOutcome::Finished);
        prop_assert!(failure_reasons(&events).is_empty());
        prop_assert!(is_kept);
        prop_assert!(is_logged, "{:?}", lines);
    }
}
