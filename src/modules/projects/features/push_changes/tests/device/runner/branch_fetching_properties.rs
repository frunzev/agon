use std::collections::BTreeMap;
use std::future::pending;
use std::path::Path;
use std::time::Duration;

use agon_modules::projects::{BranchFetchProblem, fetch_task_branch};
use agon_shared::git::CloneLocks;
use proptest::option;
use proptest::prelude::*;
use tempfile::TempDir;
use tokio::runtime::Runtime;
use tokio::sync::mpsc::UnboundedReceiver;
use tokio::time::{sleep, timeout};

use crate::support::runner::git_support::{commit_empty, run_git};
use crate::support::runner::shared_tasks::SharedTask;
use crate::support::runner::silent_git_server::SilentGitServer;
use crate::support::runner::support::{TestResult, to_case_error};

type KnownBranches = BTreeMap<String, String>;

const GIT_CASES: u32 = 6;
const SILENT_CASES: u32 = 2;
const NO_SHRINKING: u32 = 0;
const MOST_COMMITS: usize = 2;
const HERE: usize = 0;
const ELSEWHERE: usize = 1;
const SHORT_LIMIT: Duration = Duration::from_millis(500);
const PATIENCE: Duration = Duration::from_secs(60);

pub fn create_repository_of(server: &SilentGitServer) -> TestResult<TempDir> {
    let repository = tempfile::tempdir()?;
    let folder = repository.path();
    run_git(folder, &["init", "--quiet"])?;
    run_git(folder, &["remote", "add", "origin", "nowhere"])?;
    server.become_origin_of(folder)?;
    Ok(repository)
}

pub async fn has_ended(ended: &mut UnboundedReceiver<()>) -> bool {
    timeout(PATIENCE, ended.recv()).await == Ok(Some(()))
}

fn list_known_branches(repository: &Path) -> TestResult<KnownBranches> {
    let format = "--format=%(refname:lstrip=3) %(objectname)";
    let listing = ["for-each-ref", format, "refs/remotes/origin"];
    let mut known_branches = KnownBranches::new();
    for line in run_git(repository, &listing)?.lines() {
        let (name, commit) = line.split_once(' ').ok_or("no commit")?;
        known_branches.insert(name.to_owned(), commit.to_owned());
    }
    Ok(known_branches)
}

fn replace_release_branch(origin: &Path, successor: &str) -> TestResult<()> {
    run_git(origin, &["branch", "--quiet", "-D", "release"])?;
    run_git(origin, &["branch", successor, "main"])?;
    Ok(())
}

fn push_elsewhere(task: &SharedTask, commit_count: usize) -> TestResult<()> {
    if commit_count == 0 {
        return Ok(());
    }
    let elsewhere = task.prepare_on(ELSEWHERE)?;
    for _ in 0..commit_count {
        commit_empty(&elsewhere.worktree.folder, "Pushed elsewhere")?;
    }
    elsewhere.push()
}

fn fetch_twice(
    commit_count: usize,
    release_successor: Option<&str>,
) -> TestResult<(KnownBranches, KnownBranches)> {
    let task = SharedTask::titled("shared-work", &[])?;
    run_git(&task.origin, &["branch", "release", "main"])?;
    let here = task.prepare_on(HERE)?;
    let mut expected_branches = list_known_branches(&here.cached_clone)?;
    if let Some(successor) = release_successor {
        replace_release_branch(&task.origin, successor)?;
    }
    push_elsewhere(&task, commit_count)?;

    here.fetch()?;
    if commit_count > 0 {
        let pushed_branch = format!("refs/heads/{}", here.branch);
        let pushed_commit =
            run_git(&task.origin, &["rev-parse", &pushed_branch])?;
        expected_branches.insert(here.branch.clone(), pushed_commit);
        run_git(&task.origin, &["update-ref", "-d", &pushed_branch])?;
    }
    here.fetch()?;
    Ok((list_known_branches(&here.cached_clone)?, expected_branches))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(GIT_CASES))]

    #[test]
    fn test_fetch_task_branch_property_learns_and_keeps_only_its_own_branch(
        commit_count in 0..=MOST_COMMITS,
        release_successor in option::of("release/[0-9]{1,3}"),
    ) {
        let (known_branches, expected_branches) =
            fetch_twice(commit_count, release_successor.as_deref())
                .map_err(to_case_error)?;

        prop_assert_eq!(known_branches, expected_branches);
    }
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: SILENT_CASES,
        max_shrink_iters: NO_SHRINKING,
        ..ProptestConfig::default()
    })]

    #[test]
    fn test_fetch_task_branch_property_a_stop_ends_the_wait_for_the_clone(
        branch in "task/[a-z-]{1,20}",
        stop_after in 0_u64..20,
    ) {
        let repository = tempfile::tempdir().map_err(to_case_error)?;
        let clone_locks = CloneLocks::default();
        let clone_lock = clone_locks.lock_for(repository.path());
        let runtime = Runtime::new().map_err(to_case_error)?;

        let fetched = runtime.block_on(async {
            let _held_by_another_step = clone_lock.lock().await;
            let stopped = sleep(Duration::from_millis(stop_after));
            fetch_task_branch(
                repository.path(),
                &branch,
                &clone_locks,
                PATIENCE,
                stopped,
            )
            .await
        });

        prop_assert!(matches!(fetched, Err(BranchFetchProblem::Stopped)));
    }

    #[test]
    fn test_fetch_task_branch_property_a_stop_ends_a_silent_fetch(
        branch in "task/[a-z-]{1,20}",
    ) {
        let mut server = SilentGitServer::start().map_err(to_case_error)?;
        let repository =
            create_repository_of(&server).map_err(to_case_error)?;
        let clone_locks = CloneLocks::default();
        let runtime = Runtime::new().map_err(to_case_error)?;

        let (fetched, is_ended) = runtime.block_on(async {
            let stopped = async {
                server.accepted.recv().await;
            };
            let fetched = fetch_task_branch(
                repository.path(),
                &branch,
                &clone_locks,
                PATIENCE,
                stopped,
            )
            .await;
            (fetched, has_ended(&mut server.ended).await)
        });

        prop_assert!(matches!(fetched, Err(BranchFetchProblem::Stopped)));
        prop_assert!(is_ended, "git still waits for the server");
        let clone_lock = clone_locks.lock_for(repository.path());
        prop_assert!(clone_lock.try_lock().is_ok());
    }

    #[test]
    fn test_fetch_task_branch_property_the_limit_ends_a_silent_fetch(
        branch in "task/[a-z-]{1,20}",
    ) {
        let mut server = SilentGitServer::start().map_err(to_case_error)?;
        let repository =
            create_repository_of(&server).map_err(to_case_error)?;
        let runtime = Runtime::new().map_err(to_case_error)?;

        let (fetched, is_left_waiting) = runtime.block_on(async {
            let fetched = fetch_task_branch(
                repository.path(),
                &branch,
                &CloneLocks::default(),
                SHORT_LIMIT,
                pending(),
            )
            .await;
            let has_connected = server.accepted.try_recv().is_ok();
            let is_left_waiting =
                has_connected && !has_ended(&mut server.ended).await;
            (fetched, is_left_waiting)
        });

        let is_too_slow = matches!(
            fetched,
            Err(BranchFetchProblem::TooSlow(limit)) if limit == SHORT_LIMIT
        );
        prop_assert!(is_too_slow, "{:?}", fetched);
        prop_assert!(!is_left_waiting, "git still waits for the server");
    }
}
