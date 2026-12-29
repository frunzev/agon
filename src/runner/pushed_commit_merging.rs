use orchestration_hub::clone_worktrees::CloneWorktree;

use crate::git_command::{GitError, REMOTE_NAME, run_git};
use crate::uncommitted_changes::run_git_as_committer;
use crate::unpushed_commits::has_commits_beyond;

pub async fn merge_pushed_commits(
    worktree: &CloneWorktree,
    branch: &str,
    pushed_commit: &str,
    commit: &str,
) -> Result<Option<String>, GitError> {
    if !has_commits_beyond(worktree, &[pushed_commit], commit).await? {
        return Ok(None);
    }

    let merging = [
        "merge-tree",
        "--write-tree",
        "--name-only",
        commit,
        pushed_commit,
    ];
    let merged_files = run_git(worktree, &merging).await?;

    let subject = format!("Merge {REMOTE_NAME}/{branch}");
    let committing = [
        "commit-tree",
        merged_files.trim(),
        "-p",
        commit,
        "-p",
        pushed_commit,
        "-m",
        &subject,
    ];
    let merge_commit = run_git_as_committer(worktree, &committing).await?;
    Ok(Some(merge_commit.trim().to_owned()))
}
