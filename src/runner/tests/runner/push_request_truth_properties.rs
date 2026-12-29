use std::collections::BTreeSet;
use std::future::pending;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use orchestration_hub::clone_worktrees::CloneWorktree;
use orchestration_runner::agent_run_executor::AgentRunExecutor;
use orchestration_runner::approval_notes::describe_push;
use orchestration_runner::branch_pusher::{
    BranchPusher, GitBranchPusher, PUSH_LIMIT,
};
use orchestration_runner::git_command::GitError;
use orchestration_runner::run_executor::{RunExecutor, RunOutcome};
use orchestration_runner::server_branches::{
    ServerBranches, learn_server_branches, read_server_branches,
};
use proptest::collection::{btree_map, btree_set, vec};
use proptest::prelude::*;
use proptest::sample::{Index, select};
use tokio::runtime::Runtime;

use crate::fake_server::FakeServer;
use crate::git_support::{list_pushed_branches, run_git};
use crate::late_commit_execution_tests::{
    MOST_COMMITS, REPOSITORY_ADDRESS, commit_each, finish_push,
    number_subjects,
};
use crate::left_traces::{LEFT_TRACES, LeftTrace, leave_trace};
use crate::server_rules::CancellationRule;
use crate::shared_tasks::{SharedTask, TaskCopy};
use crate::support::{TestResult, to_case_error};
use crate::waiting_push_execution_tests::approve_after;

const REQUEST_CASES: u32 = 8;
const LOOK_CASES: u32 = 4;
const HERE: usize = 1;
const IDLE_TITLE: &str = "look-around";
const WHOLE_COMMIT: &str = "[0-9a-f]{40}|[0-9a-f]{64}";

struct CommittedWork {
    task: SharedTask,
    copy: TaskCopy,
    subjects: Vec<String>,
}

#[derive(Default)]
struct OnceRefusedPusher {
    is_refused: Arc<AtomicBool>,
}

impl BranchPusher for OnceRefusedPusher {
    async fn push_branch(
        &self,
        worktree: &CloneWorktree,
        commit: &str,
        branch: &str,
    ) -> Result<(), GitError> {
        if !self.is_refused.swap(true, Ordering::Relaxed) {
            return Err(GitError::Failed {
                arguments: "push".to_owned(),
                output: "the connection was lost".to_owned(),
            });
        }
        GitBranchPusher.push_branch(worktree, commit, branch).await
    }
}

fn commit_work(commit_count: usize) -> TestResult<CommittedWork> {
    let task = SharedTask::titled(IDLE_TITLE, &[])?;
    let copy = task.prepare_on(HERE)?;
    let subjects = number_subjects("Work", commit_count);
    commit_each(&copy.worktree.folder, &subjects)?;
    Ok(CommittedWork {
        task,
        copy,
        subjects,
    })
}

fn list_commits_below_the_tip(
    copy: &TaskCopy,
    commit_count: usize,
) -> TestResult<Vec<String>> {
    let limit = format!("--max-count={}", commit_count - 1);
    let listing = ["rev-list", "--skip=1", &limit, "HEAD"];
    let commits = run_git(&copy.worktree.folder, &listing)?;
    Ok(commits.lines().map(ToString::to_string).collect())
}

fn grow_server_branch(origin: &Path, branch: &str) -> TestResult<()> {
    let making = ["commit-tree", "main^{tree}", "-p", "main", "-m", branch];
    let newer_commit = run_git(origin, &making)?;
    let reference = format!("refs/heads/{branch}");
    run_git(origin, &["update-ref", &reference, &newer_commit])?;
    Ok(())
}

fn make_up_the_pushed_branch(folder: &Path) -> TestResult<()> {
    let branch = run_git(folder, &["branch", "--show-current"])?;
    let origin_main = "refs/remotes/origin/main";
    let making_up = [
        "commit-tree",
        "HEAD^{tree}",
        "-p",
        origin_main,
        "-m",
        "Unseen",
    ];
    let unseen_commit = run_git(folder, &making_up)?;
    let pushed_branch = format!("refs/remotes/origin/{branch}");
    run_git(folder, &["update-ref", &pushed_branch, &unseen_commit])?;
    Ok(())
}

fn end_step_once_refused(
    work: &CommittedWork,
    server: Arc<FakeServer>,
    pusher: OnceRefusedPusher,
) -> TestResult<RunOutcome> {
    let configuration = work.task.configure_runner(HERE)?;
    let executor = AgentRunExecutor::new(server, pusher, &configuration)?;
    let working = executor.execute(work.task.assignment.clone());
    Ok(Runtime::new()?.block_on(working))
}

fn learn_from_server(copy: &TaskCopy) -> TestResult<ServerBranches> {
    let learning =
        learn_server_branches(&copy.cached_clone, PUSH_LIMIT, pending());
    Ok(Runtime::new()?.block_on(learning)?)
}

fn list_references(copy: &TaskCopy) -> TestResult<String> {
    run_git(&copy.worktree.folder, &["for-each-ref"])
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(REQUEST_CASES))]

    #[test]
    fn test_publish_commits_property_the_request_shows_what_goes_out(
        commit_count in 2..=MOST_COMMITS + 1,
        traces in vec(
            (select(LEFT_TRACES.to_vec()), any::<Index>()),
            1..=LEFT_TRACES.len(),
        ),
        has_server_moved_on in any::<bool>(),
    ) {
        let CommittedWork { task, copy, subjects } =
            commit_work(commit_count).map_err(to_case_error)?;
        let lower_commits = list_commits_below_the_tip(&copy, commit_count)
            .map_err(to_case_error)?;
        for (trace, position) in traces {
            leave_trace(&copy, position.get(&lower_commits), trace)
                .map_err(to_case_error)?;
        }
        if has_server_moved_on {
            grow_server_branch(&task.origin, "main").map_err(to_case_error)?;
        }

        let finished = finish_push(&task, &copy.branch, GitBranchPusher)
            .map_err(to_case_error)?;

        let push_note =
            describe_push(commit_count, &copy.branch, REPOSITORY_ADDRESS);
        prop_assert!(finished.log_lines.contains(&push_note));
        prop_assert_eq!(finished.pushed_subjects, subjects);
        prop_assert_eq!(finished.shown_commits, [finished.pushed_commits]);
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(LOOK_CASES))]

    #[test]
    fn test_push_checkout_property_a_second_try_takes_nothing_made_up_along(
        commit_count in 1..=MOST_COMMITS,
    ) {
        let work = commit_work(commit_count).map_err(to_case_error)?;
        let server = approve_after(make_up_the_pushed_branch, &work.copy);
        let pusher = OnceRefusedPusher::default();

        let outcome = end_step_once_refused(&work, server, pusher)
            .map_err(to_case_error)?;

        let pushed_branches =
            list_pushed_branches(&work.task.origin).map_err(to_case_error)?;
        prop_assert_eq!(outcome, RunOutcome::Failed);
        prop_assert!(pushed_branches.is_empty(), "{:?}", pushed_branches);
    }

    #[test]
    fn test_push_checkout_property_a_stop_ends_the_look_for_newer_commits(
        commit_count in 1..=MOST_COMMITS,
    ) {
        let work = commit_work(commit_count).map_err(to_case_error)?;
        let own_commit = work.copy.read_commit().map_err(to_case_error)?;
        let pusher = OnceRefusedPusher::default();
        let rule = CancellationRule::OnceSet(Arc::clone(&pusher.is_refused));
        let server = FakeServer::with_queue(Vec::new()).cancelling(rule);

        let outcome = end_step_once_refused(&work, Arc::new(server), pusher)
            .map_err(to_case_error)?;

        let kept_commit = work.copy.read_commit().map_err(to_case_error)?;
        let pushed_branches =
            list_pushed_branches(&work.task.origin).map_err(to_case_error)?;
        prop_assert_eq!(outcome, RunOutcome::Cancelled);
        prop_assert_eq!(kept_commit, own_commit);
        prop_assert!(pushed_branches.is_empty(), "{:?}", pushed_branches);
    }

    #[test]
    fn test_learn_server_branches_property_commits_come_references_stay(
        other_branches in btree_set("[a-z]{5,8}", 0..=2),
    ) {
        let task =
            SharedTask::titled(IDLE_TITLE, &[]).map_err(to_case_error)?;
        let copy = task.prepare_on(HERE).map_err(to_case_error)?;
        let commit = copy.read_commit().map_err(to_case_error)?;
        leave_trace(&copy, &commit, LeftTrace::LinkedMainBranch)
            .map_err(to_case_error)?;
        let mut grown_branches: BTreeSet<String> = other_branches;
        grown_branches.insert("main".to_owned());
        for branch in &grown_branches {
            grow_server_branch(&task.origin, branch).map_err(to_case_error)?;
        }
        let earlier_references =
            list_references(&copy).map_err(to_case_error)?;

        let learned = learn_from_server(&copy).map_err(to_case_error)?;

        let learned_branches: BTreeSet<String> =
            learned.keys().cloned().collect();
        prop_assert_eq!(learned_branches, grown_branches);
        for (branch, commit) in &learned {
            let reading = ["log", "--max-count=1", "--format=%s", commit];
            let subject = run_git(&copy.worktree.folder, &reading)
                .map_err(to_case_error)?;
            prop_assert_eq!(&subject, branch);
        }
        let references = list_references(&copy).map_err(to_case_error)?;
        prop_assert_eq!(references, earlier_references);
    }
}

proptest! {
    #[test]
    fn test_read_server_branches_property_only_whole_commits_count(
        branches in btree_map(
            "[a-z]{1,8}(/[a-z0-9]{1,8})?",
            WHOLE_COMMIT,
            0..4,
        ),
        other_lines in vec(
            prop_oneof![
                r"[^\t\n]{0,40}",
                r"[0-9a-f]{1,39}\trefs/heads/[a-z]{1,8}",
                r"[g-z]{40}\trefs/heads/[a-z]{1,8}",
                r"[0-9a-f]{40}\trefs/tags/[a-z]{1,8}",
            ],
            0..4,
        ),
    ) {
        let mut lines = other_lines;
        for (branch, commit) in &branches {
            lines.push(format!("{commit}\trefs/heads/{branch}"));
        }

        let read_branches = read_server_branches(&lines.join("\n"));

        prop_assert_eq!(read_branches, branches);
    }
}
