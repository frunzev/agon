use std::fs;
use std::sync::Arc;

use agon_modules::agents::Rule;
use agon_modules::tasks::RunOutcome;
use proptest::collection::vec;
use proptest::prelude::*;
use tokio::runtime::Runtime;

use crate::support::runner::assignments::{follow_up_with, rule_titled};
use crate::support::runner::executor_support::execute_and_read_events;
use crate::support::runner::fake_agent::read_prompt;
use crate::support::runner::fake_server::FakeServer;
use crate::support::runner::leftover_changes::AGENTS_FILE_NAME;
use crate::support::runner::shared_tasks::SharedTask;
use crate::support::runner::support::{TestResult, to_case_error};

const RUN_CASES: u32 = 4;
const PROJECT_FILES: [(&str, &str); 1] = [(AGENTS_FILE_NAME, PROJECT_NOTES)];
const PROJECT_NOTES: &str = "# Project\nUse pnpm.\n";
const FIRST_RULE_NUMBER: u128 = 0x300;
const RUNNER_NUMBER: usize = 1;
const TASK_TITLE: &str = "fix-it";
const KEPT_SESSION: &str = "session-fix-it";
const NEXT_MESSAGE: &str = "add-tests";
const NO_RULES_NOW: &str = "No rules are set here now.";

fn numbered_rules(enabled_flags: &[bool]) -> TestResult<Vec<Rule>> {
    let mut rules = Vec::new();
    for (position, is_enabled) in enabled_flags.iter().enumerate() {
        let number = FIRST_RULE_NUMBER + u128::try_from(position)?;
        let title = format!("Rule number {position}");
        rules.push(rule_titled(number, &title, *is_enabled));
    }
    Ok(rules)
}

fn prepare_task(has_project_notes: bool) -> TestResult<SharedTask> {
    let file_count = usize::from(has_project_notes);
    SharedTask::titled(TASK_TITLE, &PROJECT_FILES[..file_count])
}

fn work_on(task: &SharedTask, server: FakeServer) -> TestResult<RunOutcome> {
    let configuration = task.configure_runner(RUNNER_NUMBER)?;
    let server = Arc::new(server);
    let working = execute_and_read_events(
        &server,
        &configuration,
        task.assignment.clone(),
    );
    let (outcome, _events) = Runtime::new()?.block_on(working)?;
    Ok(outcome)
}

fn read_project_notes(task: &SharedTask) -> TestResult<Option<String>> {
    let here = task.prepare_on(RUNNER_NUMBER)?;
    let path = here.worktree.folder.join(AGENTS_FILE_NAME);
    if !path.exists() {
        return Ok(None);
    }
    Ok(Some(fs::read_to_string(path)?))
}

fn check_rules_told(
    prompt: &str,
    rules: &[Rule],
) -> Result<(), TestCaseError> {
    for rule in rules {
        let told_times = prompt.matches(&rule.title).count();
        prop_assert_eq!(told_times, usize::from(rule.enabled), "{}", prompt);
    }
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(RUN_CASES))]

    #[test]
    fn test_execute_property_each_start_tells_the_rules_of_now(
        first_flags in vec(any::<bool>(), 1..4),
        later_flags in vec(any::<bool>(), 1..4),
        has_project_notes in any::<bool>(),
    ) {
        let mut task =
            prepare_task(has_project_notes).map_err(to_case_error)?;

        for flags in [first_flags, later_flags] {
            task.assignment.rules =
                numbered_rules(&flags).map_err(to_case_error)?;
            let server = FakeServer::with_queue(Vec::new());
            let outcome = work_on(&task, server).map_err(to_case_error)?;

            let prompt = read_prompt(&task.folders, TASK_TITLE)
                .map_err(to_case_error)?;
            prop_assert_eq!(outcome, RunOutcome::Finished);
            check_rules_told(&prompt, &task.assignment.rules)?;
        }

        let notes = read_project_notes(&task).map_err(to_case_error)?;
        let expected_notes =
            has_project_notes.then(|| PROJECT_NOTES.to_owned());
        prop_assert_eq!(notes, expected_notes);
    }

    #[test]
    fn test_execute_property_a_kept_session_hears_the_rules_of_now(
        enabled_flags in vec(any::<bool>(), 0..4),
    ) {
        let mut task = prepare_task(false).map_err(to_case_error)?;
        task.assignment.rules =
            numbered_rules(&enabled_flags).map_err(to_case_error)?;
        task.assignment.run.agent_session = Some(KEPT_SESSION.to_owned());
        task.assignment.follow_up = follow_up_with(Some(0));
        let server = FakeServer::with_queue(Vec::new())
            .with_user_messages(&[NEXT_MESSAGE]);

        let outcome = work_on(&task, server).map_err(to_case_error)?;

        let prompt = read_prompt(&task.folders, NEXT_MESSAGE)
            .map_err(to_case_error)?;
        let are_all_off = !enabled_flags.is_empty()
            && enabled_flags.iter().all(|is_enabled| !is_enabled);
        prop_assert_eq!(outcome, RunOutcome::Finished);
        prop_assert!(prompt.starts_with(NEXT_MESSAGE));
        check_rules_told(&prompt, &task.assignment.rules)?;
        prop_assert_eq!(prompt.contains(NO_RULES_NOW), are_all_off);
    }
}
