use std::fs;

use orchestration_api::work::{RepositoryPatch, RunEvent};
use orchestration_runner::agents_file::AGENTS_FILE_NAME;
use orchestration_runner::run_executor::RunOutcome;
use orchestration_runner::unfinished_work::read_repository_patch;
use proptest::prelude::*;
use tokio::runtime::Runtime;

use crate::claude_runs::ClaudeScenario;
use crate::event_queries::{failure_reasons, unfinished_work_saves};
use crate::executor_support::STEP_NAME;
use crate::fake_agent::read_calls;
use crate::fake_server::FakeServer;
use crate::git_support::{
    clone_working_copy, describe_own_clone, origins_folder,
};
use crate::leftover_changes::{CREATED_FILE_NAMES, files_in_last_commit};
use crate::server_refusals::ServerRefusals;
use crate::support::{TestResult, to_case_error};

const WORK_CASES: u32 = 4;
const SLOW_CASES: u32 = 2;
const FEWEST_ATTEMPTS: usize = 2;
const MOST_ATTEMPTS: usize = 3;
const EARLIER_COPY: &str = "earlier/app";

fn save_earlier_work(
    scenario: &ClaudeScenario,
    file_name: &str,
    content: &str,
) -> TestResult<RepositoryPatch> {
    let project = scenario.assignment.project.as_ref().ok_or("no project")?;
    let repository = project.repositories.first().ok_or("no repository")?;
    let temporary = scenario.folders.temporary.path();
    let origin =
        origins_folder(temporary).join(format!("{}.git", repository.address));
    let earlier_copy =
        clone_working_copy(&origin, &temporary.join(EARLIER_COPY))?;
    fs::write(earlier_copy.join(file_name), content)?;

    let earlier_worktree = describe_own_clone(&earlier_copy);
    let runtime = Runtime::new()?;
    let patch = runtime.block_on(read_repository_patch(&earlier_worktree))?;
    Ok(RepositoryPatch {
        address: repository.address.clone(),
        patch,
    })
}

fn is_saved_work(event: &RunEvent) -> bool {
    match event {
        RunEvent::UnfinishedWorkSaved { changes, .. } => !changes.is_empty(),
        _ => false,
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(WORK_CASES))]

    #[test]
    fn test_execute_property_saved_work_continues_in_the_worktree_once(
        file_name in CREATED_FILE_NAMES,
        content in "[a-z ]{1,40}\n",
        attempt_count in FEWEST_ATTEMPTS..=MOST_ATTEMPTS,
    ) {
        let mut scenario = ClaudeScenario::in_repository("look-around", &[])
            .map_err(to_case_error)?;
        let saved_work = save_earlier_work(&scenario, &file_name, &content)
            .map_err(to_case_error)?;
        scenario.assignment.unfinished_work = vec![saved_work];

        for _attempt in 0..attempt_count {
            let run = scenario.run_quietly().map_err(to_case_error)?;
            prop_assert_eq!(run.outcome, RunOutcome::Finished);
        }

        let worktree = scenario.worktree().map_err(to_case_error)?;
        let continued = fs::read_to_string(worktree.join(&file_name))?;
        prop_assert_eq!(continued, content);
    }

    #[test]
    fn test_execute_property_work_of_an_unknown_repository_is_refused(
        address in "elsewhere\\.test/[a-z]{1,8}/[a-z]{1,8}",
    ) {
        let mut scenario = ClaudeScenario::in_repository("look-around", &[])
            .map_err(to_case_error)?;
        scenario.assignment.unfinished_work = vec![RepositoryPatch {
            address: address.clone(),
            patch: String::new(),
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
    fn test_execute_property_refused_saves_never_stop_the_run(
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
    }

    #[test]
    fn test_execute_property_work_unreadable_for_a_while_is_still_committed(
        name in "[a-z]{1,12}",
    ) {
        let title = format!("{name}\nplease-hide-file");
        let scenario = ClaudeScenario::in_repository(&title, &[])
            .map_err(to_case_error)?;

        let run = scenario.run_quietly().map_err(to_case_error)?;

        let worktree = scenario.worktree().map_err(to_case_error)?;
        let committed =
            files_in_last_commit(&worktree).map_err(to_case_error)?;
        prop_assert_eq!(run.outcome, RunOutcome::Finished);
        let once_hidden = format!("{name}.md");
        prop_assert!(committed.contains(&once_hidden));
    }
}
