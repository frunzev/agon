use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use agon_modules::tasks::{
    ApprovalDecision, RepositoryPatch, RunEvent, RunOutcome, read_patch_text,
};
use agon_shared::ids::DeviceId;
use proptest::option;
use proptest::prelude::*;
use tokio::runtime::Runtime;
use tokio::time::sleep;

use crate::support::runner::committed_work_properties::any_latin_text;
use crate::support::runner::event_queries::{
    has_logged, unfinished_work_saves,
};
use crate::support::runner::executor_support::server_answering;
use crate::support::runner::fake_agent::read_prompt;
use crate::support::runner::held_agents::{HOLD_AGENT, act_while_held};
use crate::support::runner::leftover_changes::CREATED_FILE_NAMES;
use crate::support::runner::newer_commits_execution_tests::work_on_runner;
use crate::support::runner::push_merging_execution_tests::{
    FIRST_RUNNER, SECOND_RUNNER, StepEnding, end_step_beside,
};
use crate::support::runner::shared_tasks::{SharedTask, TaskCopy};
use crate::support::runner::support::{TestResult, to_case_error};

const RUN_CASES: u32 = 4;
const ATTEMPTS: usize = 2;
const SAVE_POLL: Duration = Duration::from_millis(10);
const AGENT_NAME: &str = "go-on";
const OWN_RUNNER: &str = "home-pc";
const LOST_RUNNER: &str = "office-pc";
const PATCH_EXTENSION: &str = "patch";
const CONTENTS: &str = "[a-z ]{1,40}\n";

fn plan_step_here(title: &str) -> TestResult<SharedTask> {
    let mut task = SharedTask::titled(title, &[])?;
    let step = task.assignment.run.steps.first_mut().ok_or("no step")?;
    step.runner = Some(DeviceId(OWN_RUNNER.to_owned()));
    Ok(task)
}

fn save_work_elsewhere(
    task: &SharedTask,
    file_name: &str,
    content: impl AsRef<[u8]>,
    saved_by: Option<&str>,
) -> TestResult<RepositoryPatch> {
    let elsewhere = task.prepare_on(SECOND_RUNNER)?;
    fs::write(elsewhere.worktree.folder.join(file_name), content)?;
    let project = task.assignment.project.as_ref().ok_or("no project")?;
    let repository = project.repositories.first().ok_or("no repository")?;
    Ok(RepositoryPatch {
        address: repository.address.clone(),
        patch: elsewhere.read_open_work()?,
        saved_by: saved_by.map(|name| DeviceId(name.to_owned())),
    })
}

fn work_here(task: &SharedTask) -> TestResult<()> {
    let working = work_on_runner(task, FIRST_RUNNER, ApprovalDecision::Denied);
    Runtime::new()?.block_on(working)?;
    Ok(())
}

pub fn work_until(
    task: &SharedTask,
    has_happened: impl Fn(&[RunEvent]) -> bool,
) -> TestResult<StepEnding> {
    let server = server_answering(ApprovalDecision::Denied);
    let run_id = task.assignment.run.id;
    let happening = act_while_held(&task.folders, async {
        while !has_happened(&server.events_of(run_id)) {
            sleep(SAVE_POLL).await;
        }
        Ok(())
    });
    end_step_beside(task, &server, happening)
}

fn has_saved_work(events: &[RunEvent]) -> bool {
    !unfinished_work_saves(events).is_empty()
}

fn find_kept_patch(here: &TaskCopy) -> TestResult<PathBuf> {
    let task_folder = here.worktree.folder.parent().ok_or("no task folder")?;
    for entry in fs::read_dir(task_folder)? {
        let path = entry?.path();
        if path.extension().unwrap_or_default() == PATCH_EXTENSION {
            return Ok(path);
        }
    }
    Err("no patch was kept beside the folder".into())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(RUN_CASES))]

    #[test]
    fn test_execute_property_saved_work_continues_in_the_worktree_once(
        file_name in CREATED_FILE_NAMES,
        content in any_latin_text(),
        has_kept_folder in any::<bool>(),
        saved_by in option::of(Just(LOST_RUNNER)),
    ) {
        let mut task = plan_step_here(AGENT_NAME).map_err(to_case_error)?;
        if has_kept_folder {
            task.prepare_on(FIRST_RUNNER).map_err(to_case_error)?;
        }
        let saved_work =
            save_work_elsewhere(&task, &file_name, &content, saved_by)
                .map_err(to_case_error)?;
        task.assignment.unfinished_work = vec![saved_work];

        for _attempt in 0..ATTEMPTS {
            work_here(&task).map_err(to_case_error)?;
        }

        let here = task.prepare_on(FIRST_RUNNER).map_err(to_case_error)?;
        let continued_file = here.worktree.folder.join(&file_name);
        prop_assert_eq!(fs::read(continued_file)?, content);
    }

    #[test]
    fn test_execute_property_a_kept_folder_takes_no_older_copy_of_its_own(
        file_name in CREATED_FILE_NAMES,
        content in CONTENTS,
    ) {
        let mut task = plan_step_here(AGENT_NAME).map_err(to_case_error)?;
        let here = task.prepare_on(FIRST_RUNNER).map_err(to_case_error)?;
        let own_work = save_work_elsewhere(
            &task,
            &file_name,
            &content,
            Some(OWN_RUNNER),
        )
        .map_err(to_case_error)?;
        task.assignment.unfinished_work = vec![own_work];

        work_here(&task).map_err(to_case_error)?;

        let undone_file = here.worktree.folder.join(&file_name);
        prop_assert!(!undone_file.exists());
    }

    #[test]
    fn test_execute_property_work_that_does_not_fit_is_kept_and_told(
        file_name in CREATED_FILE_NAMES,
        own_content in "own [a-z]{1,20}\n",
        lost_content in any_latin_text(),
    ) {
        let title = format!("{AGENT_NAME}\n{HOLD_AGENT}");
        let mut task = plan_step_here(&title).map_err(to_case_error)?;
        let here = task.prepare_on(FIRST_RUNNER).map_err(to_case_error)?;
        let own_file = here.worktree.folder.join(&file_name);
        fs::write(&own_file, &own_content)?;
        let lost_work = save_work_elsewhere(
            &task,
            &file_name,
            &lost_content,
            Some(LOST_RUNNER),
        )
        .map_err(to_case_error)?;
        task.assignment.unfinished_work = vec![lost_work.clone()];

        let (outcome, events) =
            work_until(&task, has_saved_work).map_err(to_case_error)?;

        prop_assert_eq!(outcome, RunOutcome::Finished);
        prop_assert_eq!(fs::read_to_string(own_file)?, own_content);
        let kept_patch = find_kept_patch(&here).map_err(to_case_error)?;
        let lost_patch = read_patch_text(&lost_work.patch)?;
        prop_assert_eq!(fs::read(&kept_patch)?, lost_patch);
        let kept_name = kept_patch.file_name().unwrap_or_default();
        let kept_name = kept_name.to_string_lossy();
        prop_assert!(has_logged(&events, &kept_name), "{events:?}");
        let prompt = read_prompt(&task.folders, AGENT_NAME)
            .map_err(to_case_error)?;
        prop_assert!(prompt.contains(&*kept_name), "{prompt}");
        let saves = unfinished_work_saves(&events);
        let is_saved_again =
            saves.iter().any(|(_step, changes)| changes.contains(&lost_work));
        prop_assert!(is_saved_again, "{saves:?}");
    }
}
