use std::fs;

use agon_modules::agents::AGENTS_FILE_NAME;
use agon_modules::tasks::{RepositoryPatch, RunEvent, RunOutcome};
use proptest::prelude::*;

use crate::run_task::device::runner::changes::saved_work_taking_execution_tests::work_until;
use crate::support::runner::claude_runs::ClaudeScenario;
use crate::support::runner::event_queries::{
    failure_reasons, has_logged, log_texts, unfinished_work_saves,
};
use crate::support::runner::executor_support::STEP_NAME;
use crate::support::runner::fake_agent::read_calls;
use crate::support::runner::fake_server::FakeServer;
use crate::support::runner::held_agents::HOLD_AGENT;
use crate::support::runner::leftover_changes::{
    CREATED_FILE_NAMES, files_in_last_commit,
};
use crate::support::runner::push_merging_execution_tests::FIRST_RUNNER;
use crate::support::runner::server_refusals::{ServerRefusals, refuse};
use crate::support::runner::shared_tasks::SharedTask;
use crate::support::runner::support::to_case_error;

const WORK_CASES: u32 = 4;
const SLOW_CASES: u32 = 2;
const SAVING_NOTE_PART: &str = "changes of this step";
const SAVED_AGAIN_NOTE: &str = "The changes of this step are saved again";

fn is_saved_work(event: &RunEvent) -> bool {
    match event {
        RunEvent::UnfinishedWorkSaved { changes, .. } => !changes.is_empty(),
        _ => false,
    }
}

fn read_saving_notes(events: &[RunEvent]) -> Vec<String> {
    let mut notes = log_texts(events);
    notes.retain(|text| text.contains(SAVING_NOTE_PART));
    notes
}

fn is_saved_again(events: &[RunEvent]) -> bool {
    has_logged(events, SAVED_AGAIN_NOTE)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(WORK_CASES))]

    #[test]
    fn test_execute_property_work_of_an_unknown_repository_is_refused(
        address in "elsewhere\\.test/[a-z]{1,8}/[a-z]{1,8}",
    ) {
        let mut scenario = ClaudeScenario::in_repository("look-around", &[])
            .map_err(to_case_error)?;
        scenario.assignment.unfinished_work = vec![RepositoryPatch {
            address: address.clone(),
            patch: String::new(),
            saved_by: None,
        }];

        let reason = scenario.check_run_fails_before_agent_starts()?;

        prop_assert!(reason.ends_with(&address), "{reason}");
    }

    #[test]
    fn test_execute_property_a_folder_in_place_of_the_rules_file_is_kept(
        kept_name in CREATED_FILE_NAMES,
        content in "[a-z ]{0,20}",
    ) {
        let scenario = ClaudeScenario::in_repository("look-around", &[])
            .map_err(to_case_error)?;
        let first = scenario.run_quietly().map_err(to_case_error)?;
        let worktree = scenario.worktree().map_err(to_case_error)?;
        let blocking_folder = worktree.join(AGENTS_FILE_NAME);
        let kept_file = blocking_folder.join(kept_name);
        fs::create_dir(&blocking_folder)?;
        fs::write(&kept_file, &content)?;

        let retried = scenario.run_quietly().map_err(to_case_error)?;

        let reasons = failure_reasons(&retried.events);
        let calls = read_calls(&scenario.folders).map_err(to_case_error)?;
        prop_assert_eq!(first.outcome, RunOutcome::Finished);
        prop_assert_eq!(retried.outcome, RunOutcome::Failed);
        prop_assert_eq!(reasons.len(), 1);
        prop_assert!(reasons[0].contains(AGENTS_FILE_NAME), "{reasons:?}");
        prop_assert_eq!(calls.len(), 1);
        prop_assert_eq!(fs::read_to_string(&kept_file)?, content);
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(SLOW_CASES))]

    #[test]
    fn test_execute_property_refused_saves_are_told_and_never_stop_the_run(
        name in "[a-z]{1,12}",
    ) {
        let title = format!("{name}\nplease-write-own-file\nplease-linger");
        let scenario = ClaudeScenario::in_repository(&title, &[])
            .map_err(to_case_error)?;
        let refusals = ServerRefusals::of_events(is_saved_work);
        let server = FakeServer::with_queue(Vec::new()).refusing(refusals);

        let run = scenario.run_on(server).map_err(to_case_error)?;

        let cleared_save = (STEP_NAME.to_owned(), Vec::new());
        prop_assert_eq!(run.outcome, RunOutcome::Finished);
        prop_assert_eq!(unfinished_work_saves(&run.events), [cleared_save]);
        let notes = read_saving_notes(&run.events);
        prop_assert_eq!(notes.len(), 1);
        prop_assert!(notes[0].ends_with(&refuse().reason), "{notes:?}");
    }

    #[test]
    fn test_execute_property_work_unreadable_for_a_while_is_told_and_kept(
        name in "[a-z]{1,12}",
    ) {
        let title = format!("{name}\nplease-hide-file\n{HOLD_AGENT}");
        let task = SharedTask::titled(&title, &[]).map_err(to_case_error)?;

        let (outcome, events) =
            work_until(&task, is_saved_again).map_err(to_case_error)?;

        let once_hidden = format!("{name}.md");
        let notes = read_saving_notes(&events);
        prop_assert_eq!(notes.len(), 2);
        prop_assert!(notes[0].contains(&once_hidden), "{notes:?}");
        prop_assert_eq!(&notes[1], SAVED_AGAIN_NOTE);
        let here = task.prepare_on(FIRST_RUNNER).map_err(to_case_error)?;
        let committed = files_in_last_commit(&here.worktree.folder)
            .map_err(to_case_error)?;
        prop_assert_eq!(outcome, RunOutcome::Finished);
        prop_assert!(committed.contains(&once_hidden));
    }
}
