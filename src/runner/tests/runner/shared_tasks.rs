use std::fs;
use std::future::pending;
use std::path::{Path, PathBuf};

use orchestration_api::work::RunAssignment;
use orchestration_core::workspace::AgentAccess;
use orchestration_hub::clone_locks::CloneLocks;
use orchestration_hub::clone_worktrees::CloneWorktree;
use orchestration_hub::workspace_mounts::GIT_DIRECTORY_NAME;
use orchestration_hub::worktree_plan::plan_worktree;
use orchestration_hub::worktrees::create_worktrees;
use orchestration_runner::branch_fetching::{
    BRANCH_FETCH_LIMIT, fetch_task_branch,
};
use orchestration_runner::newer_commits::{
    NewerCommits, NewerCommitsProblem, take_newer_commits,
};
use orchestration_runner::runner_configuration::{
    RunnerConfiguration, WorktreeRoots,
};
use orchestration_runner::working_steps::WorkingSteps;
use orchestration_runner::worktree_request::describe_worktree_request;
use tokio::runtime::Runtime;

use crate::assignments::{assignment_for, claude_task};
use crate::executor_support::RUN_NUMBER;
use crate::fake_agent::{
    AgentFolders, local_configuration, prepare_agent_folders,
};
use crate::git_support::{
    commit_empty, create_bare_origin, read_work_patch, repository_at, run_git,
};
use crate::support::TestResult;

pub type CatchingUp = Result<NewerCommits, NewerCommitsProblem>;

const REPOSITORY_NAME: &str = "app";

pub struct SharedTask {
    pub folders: AgentFolders,
    pub origin: PathBuf,
    pub assignment: RunAssignment,
}

pub struct TaskCopy {
    pub cached_clone: PathBuf,
    pub worktree: CloneWorktree,
    pub branch: String,
}

pub fn write_files(
    folder: &Path,
    file_names: &[&str],
    content: impl AsRef<[u8]>,
) -> TestResult<()> {
    for file_name in file_names {
        fs::write(folder.join(file_name), &content)?;
    }
    Ok(())
}

pub fn change_file(
    folder: &Path,
    file_name: &str,
    content: Option<impl AsRef<[u8]>>,
) -> TestResult<()> {
    let changed_file = folder.join(file_name);
    if let Some(content) = content {
        fs::write(&changed_file, content)?;
    } else if changed_file.exists() {
        fs::remove_file(&changed_file)?;
    }
    Ok(())
}

impl SharedTask {
    pub fn titled(title: &str, files: &[(&str, &str)]) -> TestResult<Self> {
        let folders = prepare_agent_folders()?;
        let root = folders.temporary.path();
        let origin = create_bare_origin(root, REPOSITORY_NAME, files)?;
        let repository =
            repository_at(&origin, AgentAccess::PushAfterApproval);
        let task = claude_task(RUN_NUMBER, title);
        let assignment =
            assignment_for(task, None, vec![repository], RUN_NUMBER)?;
        Ok(Self {
            folders,
            origin,
            assignment,
        })
    }

    pub fn configure_runner(
        &self,
        runner_number: usize,
    ) -> TestResult<RunnerConfiguration> {
        let runner_name = format!("runner-{runner_number}");
        let runner_folder = self.folders.temporary.path().join(runner_name);
        let worktree_roots = WorktreeRoots {
            cache_root: runner_folder.join("cache"),
            worktrees_root: runner_folder.join("worktrees"),
        };
        Ok(RunnerConfiguration {
            worktree_roots,
            ..local_configuration(&self.folders, 1)?
        })
    }

    pub fn prepare_on(&self, runner_number: usize) -> TestResult<TaskCopy> {
        let configuration = self.configure_runner(runner_number)?;
        let request = describe_worktree_request(
            &self.assignment,
            &configuration.worktree_roots,
            &configuration.clone_source,
        );
        let plan = plan_worktree(&request)?;
        create_worktrees(&plan, &CloneLocks::default())?;
        let planned = plan.repositories.first().ok_or("no repository")?;
        let worktree = CloneWorktree {
            folder: planned.worktree.clone(),
            clone_git_folder: planned.cached_clone.join(GIT_DIRECTORY_NAME),
        };
        Ok(TaskCopy {
            cached_clone: planned.cached_clone.clone(),
            worktree,
            branch: plan.branch,
        })
    }
}

impl TaskCopy {
    pub fn fetch(&self) -> TestResult<()> {
        let clone_locks = CloneLocks::default();
        let fetching = fetch_task_branch(
            &self.cached_clone,
            &self.branch,
            &clone_locks,
            BRANCH_FETCH_LIMIT,
            pending(),
        );
        Runtime::new()?.block_on(fetching)?;
        Ok(())
    }

    pub fn catch_up(
        &self,
        steps_in_folder: &WorkingSteps,
    ) -> TestResult<CatchingUp> {
        self.fetch()?;
        let catching_up =
            take_newer_commits(&self.worktree, &self.branch, steps_in_folder);
        Ok(Runtime::new()?.block_on(catching_up))
    }

    pub fn commit_files(
        &self,
        file_names: &[&str],
        text: &str,
    ) -> TestResult<()> {
        let folder = &self.worktree.folder;
        write_files(folder, file_names, text)?;
        run_git(folder, &["add", "--all", "--force"])?;
        commit_empty(folder, "Change files")
    }

    pub fn read_open_work(&self) -> TestResult<String> {
        let reading = read_work_patch(&self.worktree);
        Ok(Runtime::new()?.block_on(reading)?)
    }

    pub fn read_commit(&self) -> TestResult<String> {
        run_git(&self.worktree.folder, &["rev-parse", "HEAD"])
    }

    pub fn push(&self) -> TestResult<()> {
        let target = format!("HEAD:refs/heads/{}", self.branch);
        let pushing = ["push", "--quiet", "origin", &target];
        run_git(&self.worktree.folder, &pushing)?;
        Ok(())
    }
}
