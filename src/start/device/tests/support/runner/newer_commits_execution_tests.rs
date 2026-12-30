use std::fs;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use agon_modules::projects::{
    NewerCommitsProblem, compose_newer_commits_section,
    describe_missed_commits,
};
use agon_modules::tasks::{ApprovalDecision, RunEvent, RunOutcome};
use proptest::prelude::*;
use tokio::runtime::Runtime;

use crate::support::runner::assignments::follow_up_with;
use crate::support::runner::event_queries::{branches, has_logged, log_lines};
use crate::support::runner::executor_support::{
    STEP_NAME, execute_and_read_events, server_answering,
};
use crate::support::runner::fake_agent::{read_calls, read_prompt};
use crate::support::runner::fake_server::FakeServer;
use crate::support::runner::git_support::{branch_subjects, commit_empty};
use crate::support::runner::push_merging_execution_tests::{
    StepEnding, end_step_beside,
};
use crate::support::runner::server_rules::CancellationRule;
use crate::support::runner::shared_tasks::{SharedTask, TaskCopy};
use crate::support::runner::silent_git_server::SilentGitServer;
use crate::support::runner::support::{TestResult, to_case_error};

const COMMITTING_TITLE: &str = "add-feature\nplease-commit";
const IDLE_TITLE: &str = "look-around";
const IDLE_SESSION: &str = "session-look-around";
const NEXT_MESSAGE: &str = "add-tests";
const OLD_FILE: &str = "draft.md";
const ORIGIN_START_COMMIT: &str = "Start";
const AGENT_COMMIT: &str = "Change by add-feature";
const REPOSITORY_ADDRESS: &str = "local.test/acme/app";
const REPOSITORY_FOLDER: &str = "app";
const MISSED_COMMITS: &str = "works without the newest commits";
const FAILED_LOOK: &str = "could not look for newer commits";
const POSSIBLY_OLD_CODE: &str = "could not be fetched";
const STOP_CASES: u32 = 2;
const MOST_OWN_COMMITS: usize = 2;
const FIRST_RUNNER: usize = 1;
const SECOND_RUNNER: usize = 2;

pub async fn work_on_runner(
    task: &SharedTask,
    runner_number: usize,
    decision: ApprovalDecision,
) -> TestResult<Vec<RunEvent>> {
    let configuration = task.configure_runner(runner_number)?;
    let server = server_answering(decision);
    let assignment = task.assignment.clone();
    let (outcome, events) =
        execute_and_read_events(&server, &configuration, assignment).await?;
    if outcome != RunOutcome::Finished {
        return Err(format!("the step ended {outcome:?}: {events:?}").into());
    }
    Ok(events)
}

#[tokio::test(flavor = "multi_thread")]
async fn a_loop_over_two_runners_pushes_every_commit_to_one_branch()
-> TestResult<()> {
    let task = SharedTask::titled(COMMITTING_TITLE, &[])?;
    let mut last_events = Vec::new();
    for runner_number in [FIRST_RUNNER, SECOND_RUNNER, FIRST_RUNNER] {
        let decision = ApprovalDecision::Approved;
        last_events = work_on_runner(&task, runner_number, decision).await?;
    }

    let branch = branches(&last_events).pop().ok_or("no worktree branch")?;
    let expected_subjects = [
        ORIGIN_START_COMMIT,
        AGENT_COMMIT,
        AGENT_COMMIT,
        AGENT_COMMIT,
    ];
    assert_eq!(branch_subjects(&task.origin, &branch)?, expected_subjects);
    assert!(!has_logged(&last_events, MISSED_COMMITS));
    Ok(())
}

fn carry_on_elsewhere(task: &SharedTask) -> TestResult<()> {
    let elsewhere = task.prepare_on(SECOND_RUNNER)?;
    commit_empty(&elsewhere.worktree.folder, "Pushed elsewhere")?;
    elsewhere.push()
}

fn leave_old_change(task: &SharedTask) -> TestResult<String> {
    let here = task.prepare_on(FIRST_RUNNER)?;
    fs::write(here.worktree.folder.join(OLD_FILE), "never pushed")?;
    carry_on_elsewhere(task)?;
    Ok(here.branch)
}

fn check_log_and_agent_learn(
    task: &SharedTask,
    branch: &str,
    problem: &NewerCommitsProblem,
) -> TestResult<()> {
    let working = work_on_runner(task, FIRST_RUNNER, ApprovalDecision::Denied);
    let events = Runtime::new()?.block_on(working)?;

    let expected_note =
        describe_missed_commits(branch, REPOSITORY_ADDRESS, problem);
    let is_logged = log_lines(&events)
        .iter()
        .any(|line| line.step_name == STEP_NAME && line.text == expected_note);
    assert!(is_logged, "{events:?}");
    let expected_section =
        compose_newer_commits_section(branch, REPOSITORY_FOLDER, problem);
    let prompt = read_prompt(&task.folders, IDLE_TITLE)?;
    assert!(prompt.contains(&expected_section), "{prompt}");
    Ok(())
}

#[test]
fn log_and_agent_learn_which_commits_a_runner_misses() -> TestResult<()> {
    let task = SharedTask::titled(IDLE_TITLE, &[])?;
    let here = task.prepare_on(FIRST_RUNNER)?;
    commit_empty(&here.worktree.folder, "Never pushed")?;
    carry_on_elsewhere(&task)?;

    let problem = NewerCommitsProblem::OwnCommits;
    check_log_and_agent_learn(&task, &here.branch, &problem)
}

#[test]
fn log_and_agent_learn_of_changes_that_were_never_pushed() -> TestResult<()> {
    let task = SharedTask::titled(IDLE_TITLE, &[])?;
    let branch = leave_old_change(&task)?;

    let problem = NewerCommitsProblem::TakenUnderOldChanges;
    check_log_and_agent_learn(&task, &branch, &problem)
}

#[test]
fn a_kept_session_learns_of_old_changes_with_the_next_message()
-> TestResult<()> {
    let mut task = SharedTask::titled(IDLE_TITLE, &[])?;
    let branch = leave_old_change(&task)?;
    task.assignment.run.agent_session = Some(IDLE_SESSION.to_owned());
    task.assignment.follow_up = follow_up_with(Some(0));
    let configuration = task.configure_runner(FIRST_RUNNER)?;
    let server = FakeServer::with_queue(Vec::new());
    let server = Arc::new(server.with_user_messages(&[NEXT_MESSAGE]));

    let assignment = task.assignment.clone();
    let working = execute_and_read_events(&server, &configuration, assignment);
    let (outcome, events) = Runtime::new()?.block_on(working)?;

    assert_eq!(outcome, RunOutcome::Finished, "{events:?}");
    let section = compose_newer_commits_section(
        &branch,
        REPOSITORY_FOLDER,
        &NewerCommitsProblem::TakenUnderOldChanges,
    );
    let prompt = read_prompt(&task.folders, NEXT_MESSAGE)?;
    assert_eq!(prompt, format!("{NEXT_MESSAGE}\n\n{section}"));
    Ok(())
}

fn stop_while_looking(
    task: &SharedTask,
    here: &TaskCopy,
) -> TestResult<StepEnding> {
    let mut git_server = SilentGitServer::start()?;
    git_server.become_origin_of(&here.worktree.folder)?;
    let is_stopped = Arc::new(AtomicBool::new(false));
    let rule = CancellationRule::OnceSet(Arc::clone(&is_stopped));
    let server = FakeServer::with_queue(Vec::new()).cancelling(rule);

    let stopping = async {
        git_server.accepted.recv().await;
        is_stopped.store(true, Ordering::Relaxed);
        Ok(())
    };
    end_step_beside(task, &Arc::new(server), stopping)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(STOP_CASES))]

    #[test]
    fn test_fetch_kept_branches_property_a_stop_ends_the_look(
        commit_count in 0..=MOST_OWN_COMMITS,
    ) {
        let task =
            SharedTask::titled(IDLE_TITLE, &[]).map_err(to_case_error)?;
        let here = task.prepare_on(FIRST_RUNNER).map_err(to_case_error)?;
        for _ in 0..commit_count {
            commit_empty(&here.worktree.folder, "Own work")
                .map_err(to_case_error)?;
        }
        let kept_commit = here.read_commit().map_err(to_case_error)?;

        let (outcome, events) =
            stop_while_looking(&task, &here).map_err(to_case_error)?;

        prop_assert_eq!(outcome, RunOutcome::Cancelled, "{:?}", events);
        let agent_calls = read_calls(&task.folders).map_err(to_case_error)?;
        prop_assert!(agent_calls.is_empty(), "{agent_calls:?}");
        let commit = here.read_commit().map_err(to_case_error)?;
        prop_assert_eq!(commit, kept_commit);
    }
}

#[test]
fn a_step_goes_on_when_the_repository_is_out_of_reach() -> TestResult<()> {
    let task = SharedTask::titled(IDLE_TITLE, &[])?;
    task.prepare_on(FIRST_RUNNER)?;
    fs::remove_dir_all(&task.origin)?;

    let working =
        work_on_runner(&task, FIRST_RUNNER, ApprovalDecision::Denied);
    let events = Runtime::new()?.block_on(working)?;

    assert!(has_logged(&events, FAILED_LOOK), "{events:?}");
    let prompt = read_prompt(&task.folders, IDLE_TITLE)?;
    assert!(prompt.contains(POSSIBLY_OLD_CODE), "{prompt}");
    Ok(())
}
