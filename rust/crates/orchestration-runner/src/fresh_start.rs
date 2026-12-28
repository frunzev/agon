use orchestration_hub::clone_worktrees::CloneWorktree;

use crate::git_command::{GitError, REMOTE_NAME, run_git};

pub(crate) async fn find_fresh_start(
    worktree: &CloneWorktree,
    task_branch: &str,
    default_branch: &str,
) -> Result<String, GitError> {
    let pushed_task_branch = name_origin_branch(task_branch);
    let finding = ["for-each-ref", pushed_task_branch.as_str()];
    if run_git(worktree, &finding).await?.is_empty() {
        return Ok(name_origin_branch(default_branch));
    }
    Ok(pushed_task_branch)
}

fn name_origin_branch(branch: &str) -> String {
    format!("refs/remotes/{REMOTE_NAME}/{branch}")
}
