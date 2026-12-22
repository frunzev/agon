use std::path::{Path, PathBuf};

use orchestration_hub::worktree_plan::{WorktreeLifetime, WorktreePlan};

use crate::git_support::RunnerFolders;
use crate::text_and_worktree_properties::worktree_folders::{
    CaseResult, create, create_origins, plan_task, prepare_folders,
};
use crate::worktree_recovery_properties::recovery_support::{
    CreationAttempt, RECOVERED_TASK, WORK_FILE_NAME, commit_work,
    delete_by_hand, try_create,
};

pub struct RecoveredTask {
    pub folders: RunnerFolders,
    pub origins: Vec<PathBuf>,
    pub plan: WorktreePlan,
}

impl RecoveredTask {
    pub fn first_worktree(&self) -> &Path {
        &self.plan.repositories[0].worktree
    }
}

pub fn create_recovered_task(
    title: &str,
    lifetime: WorktreeLifetime,
    repository_count: usize,
) -> CaseResult<RecoveredTask> {
    let folders = prepare_folders()?;
    let origins = create_origins(&folders, repository_count)?;
    let plan = plan_task(&folders, RECOVERED_TASK, title, lifetime, &origins)?;
    create(&plan)?;
    Ok(RecoveredTask {
        folders,
        origins,
        plan,
    })
}

pub fn commit_in_new_task(
    title: &str,
    lifetime: WorktreeLifetime,
    note: &str,
) -> CaseResult<(RecoveredTask, String)> {
    let task = create_recovered_task(title, lifetime, 1)?;
    let work_commit =
        commit_work(task.first_worktree(), WORK_FILE_NAME, note)?;
    Ok((task, work_commit))
}

pub fn lose_task_with_work(
    title: &str,
    lifetime: WorktreeLifetime,
    note: &str,
) -> CaseResult<(RecoveredTask, String)> {
    let (task, work_commit) = commit_in_new_task(title, lifetime, note)?;
    delete_by_hand(task.first_worktree())?;
    Ok((task, work_commit))
}

pub fn recover_lost_task(
    title: &str,
    lifetime: WorktreeLifetime,
    note: &str,
) -> CaseResult<(RecoveredTask, String, CreationAttempt)> {
    let (task, work_commit) = lose_task_with_work(title, lifetime, note)?;
    let recovery = try_create(&task.plan);
    Ok((task, work_commit, recovery))
}
