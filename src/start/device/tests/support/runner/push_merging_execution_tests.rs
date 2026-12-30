use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use agon_modules::projects::NewerCommits;
use agon_modules::tasks::{RunEvent, RunOutcome, WorkingSteps};
use tokio::runtime::Runtime;
use tokio::time::timeout;

use crate::support::runner::event_queries::failure_reasons;
use crate::support::runner::executor_support::execute_and_read_events;
use crate::support::runner::fake_server::FakeServer;
use crate::support::runner::git_support::{list_pushed_branches, run_git};
use crate::support::runner::held_agents::{HOLD_AGENT, act_while_held};
use crate::support::runner::late_commit_execution_tests::{
    commit_each, number_subjects,
};
use crate::support::runner::server_rules::CancellationRule;
use crate::support::runner::shared_tasks::{SharedTask, TaskCopy};
use crate::support::runner::silent_git_server::{SilentGitServer, SilentPart};
use crate::support::runner::support::TestResult;
use crate::support::runner::waiting_push_execution_tests::approve_after;

pub type StepEnding = (RunOutcome, Vec<RunEvent>);

pub const FIRST_RUNNER: usize = 1;
pub const SECOND_RUNNER: usize = 2;
const PATIENCE: Duration = Duration::from_secs(60);
const OBJECT_FOLDER_LENGTH: usize = 2;
const KEPT_FILE_ENDING: &str = "true";
const AGENT_FILE: &str = "NOTES.md";
const AGENT_TEXT: &str = "made by add-notes";
const OTHER_FILE: &str = "plan.md";
const OTHER_TEXT: &str = "made on the other runner";

fn plan_notes() -> TestResult<SharedTask> {
    let title = format!("add-notes\nplease-edit\n{HOLD_AGENT}");
    SharedTask::titled(&title, &[])
}

fn commit_elsewhere(
    task: &SharedTask,
    file_name: &str,
) -> TestResult<TaskCopy> {
    let elsewhere = task.prepare_on(SECOND_RUNNER)?;
    elsewhere.commit_files(&[file_name], OTHER_TEXT)?;
    Ok(elsewhere)
}

fn quiet_server() -> Arc<FakeServer> {
    Arc::new(FakeServer::with_queue(Vec::new()))
}

pub fn end_step_beside(
    task: &SharedTask,
    server: &Arc<FakeServer>,
    happening: impl Future<Output = TestResult<()>>,
) -> TestResult<StepEnding> {
    let configuration = task.configure_runner(FIRST_RUNNER)?;
    let assignment = task.assignment.clone();
    let working = execute_and_read_events(server, &configuration, assignment);
    let both = async { tokio::try_join!(working, happening) };
    let in_time =
        Runtime::new()?.block_on(async { timeout(PATIENCE, both).await });
    let (ending, ()) = in_time??;
    Ok(ending)
}

fn end_step_beside_push(
    task: &SharedTask,
    elsewhere: &TaskCopy,
) -> TestResult<StepEnding> {
    let pushing = act_while_held(&task.folders, async { elsewhere.push() });
    end_step_beside(task, &quiet_server(), pushing)
}

fn read_own_commit(task: &SharedTask) -> TestResult<String> {
    let here = task.prepare_on(FIRST_RUNNER)?;
    let own_file = format!("HEAD:{AGENT_FILE}");
    run_git(&here.worktree.folder, &["show", &own_file])
}

#[test]
fn a_refused_push_is_sent_again_with_what_the_other_runner_pushed()
-> TestResult<()> {
    let task = plan_notes()?;
    let elsewhere = commit_elsewhere(&task, OTHER_FILE)?;

    let (outcome, events) = end_step_beside_push(&task, &elsewhere)?;

    assert_eq!(outcome, RunOutcome::Finished, "{events:?}");
    let listing = ["ls-tree", "--name-only", &elsewhere.branch];
    let pushed_files = run_git(&task.origin, &listing)?;
    assert_eq!(pushed_files, "NOTES.md\nREADME.md\nplan.md");
    let here = task.prepare_on(FIRST_RUNNER)?;
    let catching_up = here.catch_up(&WorkingSteps::default())?;
    assert!(matches!(catching_up, Ok(NewerCommits::Taken)));
    Ok(())
}

#[test]
fn work_that_does_not_fit_fails_the_step_and_stays_on_its_runner()
-> TestResult<()> {
    let task = plan_notes()?;
    let elsewhere = commit_elsewhere(&task, AGENT_FILE)?;

    let (outcome, events) = end_step_beside_push(&task, &elsewhere)?;

    assert_eq!(outcome, RunOutcome::Failed);
    let reasons = failure_reasons(&events).concat();
    assert!(reasons.contains("Merge conflict in NOTES.md"), "{reasons}");
    assert_eq!(read_own_commit(&task)?, AGENT_TEXT);
    Ok(())
}

pub fn locate_commit_file(folder: &Path, commit: &str) -> TestResult<PathBuf> {
    let id = run_git(folder, &["rev-parse", commit])?;
    let (folder_name, file_name) = id.split_at(OBJECT_FOLDER_LENGTH);
    let objects = run_git(folder, &["rev-parse", "--git-path", "objects"])?;
    Ok(folder.join(objects).join(folder_name).join(file_name))
}

fn hide_older_commits(copy: &TaskCopy) -> TestResult<()> {
    let folder = &copy.worktree.folder;
    let making_up = ["commit-tree", "HEAD^^{tree}", "-m", "Harmless"];
    let harmless_commit = run_git(folder, &making_up)?;
    let harmless_file = locate_commit_file(folder, &harmless_commit)?;
    let commit_file = locate_commit_file(folder, "HEAD^")?;
    fs::rename(&commit_file, commit_file.with_extension(KEPT_FILE_ENDING))?;
    fs::copy(harmless_file, commit_file)?;
    Ok(())
}

fn uncover_older_commits(folder: &Path) -> TestResult<()> {
    let commit_file = locate_commit_file(folder, "HEAD~2")?;
    let kept_file = commit_file.with_extension(KEPT_FILE_ENDING);
    fs::rename(kept_file, commit_file)?;
    Ok(())
}

#[test]
fn commits_hidden_during_the_request_fail_the_step_and_stay_here()
-> TestResult<()> {
    let task = plan_notes()?;
    let here = task.prepare_on(FIRST_RUNNER)?;
    commit_each(&here.worktree.folder, &number_subjects("Hidden", 3))?;
    let server = approve_after(uncover_older_commits, &here);

    let hiding =
        act_while_held(&task.folders, async { hide_older_commits(&here) });
    let (outcome, events) = end_step_beside(&task, &server, hiding)?;

    assert_eq!(outcome, RunOutcome::Failed);
    let reasons = failure_reasons(&events).concat();
    assert!(
        reasons.contains("not the ones that were shown"),
        "{reasons}"
    );
    let pushed_branches = list_pushed_branches(&task.origin)?;
    assert_eq!(pushed_branches, Vec::<String>::new());
    Ok(())
}

fn lose_origin(folder: &Path) -> TestResult<()> {
    let address = run_git(folder, &["remote", "get-url", "origin"])?;
    let origin = address.strip_prefix("file://").ok_or("no local origin")?;
    fs::remove_dir_all(origin)?;
    Ok(())
}

#[test]
fn a_repository_lost_before_the_request_is_told_and_nobody_is_asked()
-> TestResult<()> {
    let task = plan_notes()?;
    let server = quiet_server();

    let losing = act_while_held(&task.folders, async {
        fs::remove_dir_all(&task.origin)?;
        Ok(())
    });
    let (outcome, events) = end_step_beside(&task, &server, losing)?;

    assert_eq!(outcome, RunOutcome::Failed);
    let reasons = failure_reasons(&events).concat();
    let expected_reason = "could not ask the git server";
    assert!(reasons.contains(expected_reason), "{reasons}");
    assert_eq!(server.approval_requests().len(), 0);
    Ok(())
}

#[test]
fn a_repository_lost_while_the_push_waits_is_told_with_both_reasons()
-> TestResult<()> {
    let task = plan_notes()?;
    let here = task.prepare_on(FIRST_RUNNER)?;
    let server = approve_after(lose_origin, &here);

    let releasing = act_while_held(&task.folders, async { Ok(()) });
    let (outcome, events) = end_step_beside(&task, &server, releasing)?;

    assert_eq!(outcome, RunOutcome::Failed);
    let reasons = failure_reasons(&events).concat();
    assert!(reasons.contains("git push origin"), "{reasons}");
    assert!(reasons.contains("git fetch failed"), "{reasons}");
    Ok(())
}

fn stop_beside_a_silent_git_server(
    task: &SharedTask,
    silent_part: SilentPart,
) -> TestResult<StepEnding> {
    let here = task.prepare_on(FIRST_RUNNER)?;
    let folder = &here.worktree.folder;
    let mut git_server = SilentGitServer::start()?;
    let is_stopped = Arc::new(AtomicBool::new(false));
    let rule = CancellationRule::OnceSet(Arc::clone(&is_stopped));

    let stopping = async {
        let falling_silent =
            async { git_server.take_over(folder, silent_part) };
        act_while_held(&task.folders, falling_silent).await?;
        git_server.accepted.recv().await;
        is_stopped.store(true, Ordering::Relaxed);
        Ok(())
    };
    let server = Arc::new(FakeServer::with_queue(Vec::new()).cancelling(rule));
    end_step_beside(task, &server, stopping)
}

#[test]
fn a_stop_ends_the_question_to_the_git_server_and_keeps_the_commits()
-> TestResult<()> {
    let task = plan_notes()?;

    let (outcome, events) =
        stop_beside_a_silent_git_server(&task, SilentPart::EveryAnswer)?;

    assert_eq!(outcome, RunOutcome::Cancelled, "{events:?}");
    assert_eq!(read_own_commit(&task)?, AGENT_TEXT);
    Ok(())
}

#[test]
fn a_stop_ends_a_push_without_an_answer_and_keeps_its_commits()
-> TestResult<()> {
    let task = plan_notes()?;

    let (outcome, events) =
        stop_beside_a_silent_git_server(&task, SilentPart::Pushes)?;

    assert_eq!(outcome, RunOutcome::Cancelled, "{events:?}");
    assert_eq!(read_own_commit(&task)?, AGENT_TEXT);
    Ok(())
}
