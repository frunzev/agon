use std::path::Path;
use std::sync::Arc;

use agon_shared::policies::ApprovalPolicy;
use orchestration_api::work::RunEvent;
use orchestration_core::approval::ApprovalAction;
use orchestration_core::run::StepStatus;
use orchestration_hub::clone_worktrees::CloneWorktree;
use orchestration_runner::approval_notes::describe_left_commits;
use orchestration_runner::branch_fetching::BranchFetchProblem;
use orchestration_runner::branch_pusher::{
    BranchPusher, GitBranchPusher, PUSH_LIMIT, PushProblem,
};
use orchestration_runner::git_command::GitError;
use orchestration_runner::run_executor::RunOutcome;
use proptest::prelude::*;
use proptest::sample::select;
use tokio::runtime::Builder;
use tokio::time::{advance, pause, resume};

use crate::approval_strategies::any_policy;
use crate::event_queries::{failure_reasons, has_status, log_texts};
use crate::executor_support::execute_and_read_events;
use crate::fake_server::FakeServer;
use crate::git_support::{
    branch_subjects, commit_empty, list_pushed_branches, list_pushed_commits,
    run_git,
};
use crate::held_agents::{HOLD_AGENT, act_while_held};
use crate::shared_tasks::{SharedTask, TaskCopy};
use crate::silent_git_server::{SilentGitServer, SilentPart};
use crate::support::{TestResult, to_case_error};
use crate::waiting_push_execution_tests::finish_step;

const GIT_CASES: u32 = 8;
const SILENT_CASES: u32 = 4;
pub const MOST_COMMITS: usize = 3;
pub const ORIGIN_START_COMMIT: &str = "Start";
const RUNNER_NUMBER: usize = 1;
pub const REPOSITORY_ADDRESS: &str = "local.test/acme/app";
const SILENT_PARTS: [SilentPart; 2] =
    [SilentPart::EveryAnswer, SilentPart::Pushes];

pub struct LateWorkPusher {
    pub late_subjects: Vec<String>,
}

impl BranchPusher for LateWorkPusher {
    async fn push_branch(
        &self,
        worktree: &CloneWorktree,
        commit: &str,
        branch: &str,
    ) -> Result<(), GitError> {
        commit_each(&worktree.folder, &self.late_subjects).map_err(
            |problem| GitError::Failed {
                arguments: "commit".to_owned(),
                output: problem.to_string(),
            },
        )?;
        GitBranchPusher.push_branch(worktree, commit, branch).await
    }
}

pub struct FinishedPush {
    pub shown_commits: Vec<Vec<String>>,
    pub log_lines: Vec<String>,
    pub pushed_commits: Vec<String>,
    pub pushed_subjects: Vec<String>,
}

pub fn number_subjects(name: &str, count: usize) -> Vec<String> {
    let mut subjects = Vec::new();
    for number in 0..count {
        subjects.push(format!("{name} {number}"));
    }
    subjects
}

pub fn commit_each(folder: &Path, subjects: &[String]) -> TestResult<()> {
    for subject in subjects {
        commit_empty(folder, subject)?;
    }
    Ok(())
}

pub fn finish_push(
    task: &SharedTask,
    branch: &str,
    pusher: impl BranchPusher,
) -> TestResult<FinishedPush> {
    let server = Arc::new(FakeServer::with_queue(Vec::new()));
    let events = finish_step(task, &server, pusher)?;

    let mut shown_commits = Vec::new();
    for request in server.approval_requests() {
        if let ApprovalAction::PushCommits { commits, .. } = request.action {
            shown_commits.push(commits);
        }
    }
    let mut pushed_subjects = branch_subjects(&task.origin, branch)?;
    pushed_subjects.retain(|subject| subject != ORIGIN_START_COMMIT);
    Ok(FinishedPush {
        shown_commits,
        log_lines: log_texts(&events),
        pushed_commits: list_pushed_commits(&task.origin, branch)?,
        pushed_subjects,
    })
}

fn end_step_beside_silence(
    task: &SharedTask,
    copy: &TaskCopy,
    silent_part: SilentPart,
) -> TestResult<(RunOutcome, Vec<RunEvent>)> {
    let folder = &copy.worktree.folder;
    let origin_address = run_git(folder, &["remote", "get-url", "origin"])?;
    let server = Arc::new(FakeServer::with_queue(Vec::new()));
    let configuration = task.configure_runner(RUNNER_NUMBER)?;
    let assignment = task.assignment.clone();
    let mut git_server = SilentGitServer::start()?;

    let working = execute_and_read_events(&server, &configuration, assignment);
    let passing_the_limit = async {
        let falling_silent =
            async { git_server.take_over(folder, silent_part) };
        act_while_held(&task.folders, falling_silent).await?;
        git_server.accepted.recv().await;
        pause();
        advance(PUSH_LIMIT).await;
        resume();
        Ok(())
    };
    let both = async { tokio::try_join!(working, passing_the_limit) };
    let runtime = Builder::new_current_thread().enable_all().build()?;
    let (ending, ()) = runtime.block_on(both)?;

    for setting in ["remote.origin.url", "remote.origin.pushurl"] {
        run_git(folder, &["config", setting, &origin_address])?;
    }
    Ok(ending)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(SILENT_CASES))]

    #[test]
    fn test_publish_commits_property_a_silent_git_server_keeps_the_commits(
        approval_policy in any_policy(),
        commit_count in 1..=MOST_COMMITS,
        silent_part in select(SILENT_PARTS.to_vec()),
    ) {
        let held_title = format!("look-around\n{HOLD_AGENT}");
        let mut task =
            SharedTask::titled(&held_title, &[]).map_err(to_case_error)?;
        task.assignment.task.approval_policy = Some(approval_policy);
        let copy = task.prepare_on(RUNNER_NUMBER).map_err(to_case_error)?;
        let subjects = number_subjects("Work", commit_count);
        commit_each(&copy.worktree.folder, &subjects)
            .map_err(to_case_error)?;

        let (outcome, events) =
            end_step_beside_silence(&task, &copy, silent_part)
                .map_err(to_case_error)?;
        let pushed_branches =
            list_pushed_branches(&task.origin).map_err(to_case_error)?;
        let next = finish_push(&task, &copy.branch, GitBranchPusher)
            .map_err(to_case_error)?;

        let reason = match silent_part {
            SilentPart::EveryAnswer => {
                BranchFetchProblem::TooSlow(PUSH_LIMIT).to_string()
            }
            SilentPart::Pushes => PushProblem::TooSlow(PUSH_LIMIT).to_string(),
        };
        let reasons = failure_reasons(&events).concat();
        prop_assert_eq!(outcome, RunOutcome::Failed);
        prop_assert!(reasons.contains(&reason), "{}", reasons);
        let must_ask = silent_part == SilentPart::Pushes
            && approval_policy != ApprovalPolicy::NeverAsk;
        let is_asked = has_status(&events, StepStatus::WaitingForApproval);
        prop_assert_eq!(is_asked, must_ask);
        prop_assert!(!pushed_branches.contains(&copy.branch));
        prop_assert_eq!(next.pushed_subjects, subjects);
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(GIT_CASES))]

    #[test]
    fn test_publish_commits_property_late_commits_wait_for_the_next_push(
        approval_policy in any_policy(),
        early_count in 1..=MOST_COMMITS,
        late_count in 0..=MOST_COMMITS,
    ) {
        let mut task =
            SharedTask::titled("look-around", &[]).map_err(to_case_error)?;
        task.assignment.task.approval_policy = Some(approval_policy);
        let copy = task.prepare_on(RUNNER_NUMBER).map_err(to_case_error)?;
        let early_subjects = number_subjects("Early", early_count);
        let late_subjects = number_subjects("Late", late_count);
        commit_each(&copy.worktree.folder, &early_subjects)
            .map_err(to_case_error)?;

        let late_work = LateWorkPusher {
            late_subjects: late_subjects.clone(),
        };
        let first = finish_push(&task, &copy.branch, late_work)
            .map_err(to_case_error)?;
        let second = finish_push(&task, &copy.branch, GitBranchPusher)
            .map_err(to_case_error)?;

        let has_late_work = late_count > 0;
        let left_note = describe_left_commits(
            late_count,
            &copy.branch,
            REPOSITORY_ADDRESS,
        );
        prop_assert_eq!(&first.pushed_subjects, &early_subjects);
        prop_assert_eq!(first.log_lines.contains(&left_note), has_late_work);
        let mut every_subject = early_subjects;
        every_subject.extend(late_subjects);
        prop_assert_eq!(second.pushed_subjects, every_subject);

        let is_asked = approval_policy != ApprovalPolicy::NeverAsk;
        let mut first_shown = Vec::new();
        let mut second_shown = Vec::new();
        if is_asked {
            first_shown.push(first.pushed_commits);
        }
        if is_asked && has_late_work {
            second_shown.push(second.pushed_commits[early_count..].to_vec());
        }
        prop_assert_eq!(first.shown_commits, first_shown);
        prop_assert_eq!(second.shown_commits, second_shown);
    }
}
