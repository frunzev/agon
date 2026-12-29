use std::path::{Path, PathBuf};
use std::{fmt::Display, fs};

use orchestration_hub::clone_locks::CloneLocks;
use orchestration_hub::worktree_plan::WorktreeLifetime;
use orchestration_hub::worktrees::create_worktrees;
use proptest::prelude::*;

use crate::git_support::{
    RunnerFolders, TestResult, commit_file, create_origin, numbered_task_id,
    plan_for, prepare_runner_folders, run_git,
};

const TWO_RUNNER_CASES: u32 = 6;
const SHARED_TASK: u128 = 0x7100;
const EARLIER_TASK: u128 = 0x7200;

struct TaskWorktree {
    task_folder: PathBuf,
    cached_clone: PathBuf,
    worktree: PathBuf,
    branch: String,
}

impl TaskWorktree {
    fn commit(&self, name: &str, text: &str) -> TestResult<()> {
        commit_file(&self.worktree, name, text)
    }

    fn push(&self) -> TestResult<String> {
        let target = format!("HEAD:refs/heads/{}", self.branch);
        run_git(&self.worktree, &["push", "--quiet", "origin", &target])
    }

    fn read_branch_in(&self, repository: &Path) -> TestResult<String> {
        run_git(repository, &["rev-parse", &self.branch])
    }
}

fn to_case_error(problem: impl Display) -> TestCaseError {
    TestCaseError::fail(problem.to_string())
}

fn prepare_on_runner(
    folders: &mut RunnerFolders,
    runner_name: &str,
    origin: &Path,
    task_number: u128,
) -> TestResult<TaskWorktree> {
    let runner_folder = folders.temporary.path().join(runner_name);
    folders.cache_root = runner_folder.join("cache");
    folders.worktrees_root = runner_folder.join("worktrees");
    let plan = plan_for(
        folders,
        numbered_task_id(task_number)?,
        "Shared work",
        WorktreeLifetime::PerTask,
        &[origin.to_path_buf()],
    )?;
    create_worktrees(&plan, &CloneLocks::default())?;
    Ok(TaskWorktree {
        cached_clone: plan.repositories[0].cached_clone.clone(),
        worktree: plan.repositories[0].worktree.clone(),
        task_folder: plan.task_folder,
        branch: plan.branch,
    })
}

fn go_on_elsewhere(
    has_earlier_clone: bool,
    name: &str,
    text: &str,
) -> TestResult<()> {
    let mut folders = prepare_runner_folders()?;
    let origin = create_origin(&folders, "app")?;
    if has_earlier_clone {
        prepare_on_runner(&mut folders, "second", &origin, EARLIER_TASK)?;
    }
    let first =
        prepare_on_runner(&mut folders, "first", &origin, SHARED_TASK)?;
    first.commit(name, text)?;
    first.push()?;

    let second =
        prepare_on_runner(&mut folders, "second", &origin, SHARED_TASK)?;

    let pushed_commit = first.read_branch_in(&origin)?;
    if second.read_branch_in(&second.worktree)? != pushed_commit {
        return Err("the second runner starts somewhere else".into());
    }
    if fs::read_to_string(second.worktree.join(name))? != text {
        return Err("the second runner lacks the pushed file".into());
    }
    second.commit("answer", "done")?;
    second.push()?;
    Ok(())
}

fn come_back(
    has_unpushed_work: bool,
    has_newer_push: bool,
) -> TestResult<(String, String)> {
    let mut folders = prepare_runner_folders()?;
    let origin = create_origin(&folders, "app")?;
    let first =
        prepare_on_runner(&mut folders, "first", &origin, SHARED_TASK)?;
    first.commit("one", "first")?;
    first.push()?;
    if has_newer_push {
        let second =
            prepare_on_runner(&mut folders, "second", &origin, SHARED_TASK)?;
        second.commit("two", "second")?;
        second.push()?;
    }
    let mut expected_commit = first.read_branch_in(&origin)?;
    if has_unpushed_work {
        first.commit("own", "kept")?;
        expected_commit = first.read_branch_in(&first.cached_clone)?;
    }
    fs::remove_dir_all(&first.task_folder)?;

    let again =
        prepare_on_runner(&mut folders, "first", &origin, SHARED_TASK)?;

    let commit = again.read_branch_in(&again.worktree)?;
    Ok((commit, expected_commit))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(TWO_RUNNER_CASES))]

    #[test]
    fn test_create_worktrees_property_another_runner_goes_on_with_pushed_work(
        has_earlier_clone in any::<bool>(),
        name in "[a-z]{1,8}\\.txt",
        text in "[a-z ]{0,30}",
    ) {
        go_on_elsewhere(has_earlier_clone, &name, &text)
            .map_err(to_case_error)?;
    }

    #[test]
    fn test_create_worktrees_property_a_kept_branch_loses_no_commit(
        has_unpushed_work in any::<bool>(),
        has_newer_push in any::<bool>(),
    ) {
        let (commit, expected_commit) =
            come_back(has_unpushed_work, has_newer_push)
                .map_err(to_case_error)?;

        prop_assert_eq!(commit, expected_commit);
    }
}
