use agon_modules::tasks::WorktreeLifetime;

use crate::run_task::device::worktree_recovery_properties::recovery_support::{
    CreationAttempt, RECOVERED_TASK, commit_work, delete_by_hand, try_create,
};
use crate::support::text_and_worktree_properties::worktree_folders::{
    CaseResult, PreparedTask, WORK_FILE_NAME, create_new_task,
};

pub fn create_recovered_task(
    title: &str,
    lifetime: WorktreeLifetime,
    repository_count: usize,
) -> CaseResult<PreparedTask> {
    create_new_task(RECOVERED_TASK, title, lifetime, repository_count)
}

pub fn commit_in_new_task(
    title: &str,
    lifetime: WorktreeLifetime,
    note: &str,
) -> CaseResult<(PreparedTask, String)> {
    let task = create_recovered_task(title, lifetime, 1)?;
    let work_commit =
        commit_work(task.first_worktree(), WORK_FILE_NAME, note)?;
    Ok((task, work_commit))
}

pub fn lose_task_with_work(
    title: &str,
    lifetime: WorktreeLifetime,
    note: &str,
) -> CaseResult<(PreparedTask, String)> {
    let (task, work_commit) = commit_in_new_task(title, lifetime, note)?;
    delete_by_hand(task.first_worktree())?;
    Ok((task, work_commit))
}

pub fn recover_lost_task(
    title: &str,
    lifetime: WorktreeLifetime,
    note: &str,
) -> CaseResult<(PreparedTask, String, CreationAttempt)> {
    let (task, work_commit) = lose_task_with_work(title, lifetime, note)?;
    let recovery = try_create(&task.plan);
    Ok((task, work_commit, recovery))
}
