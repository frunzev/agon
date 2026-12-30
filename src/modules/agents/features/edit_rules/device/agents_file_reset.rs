use std::fs;
use std::io;
use std::path::Path;

use agon_shared::git::{CloneWorktree, run_git};

use super::agents_file::{AGENTS_FILE_NAME, AgentsFileError};
use crate::tasks::RunError;

const COMMITTED_REVISION: &str = "HEAD";

pub async fn restore_project_agents_file(
    worktree: &CloneWorktree,
) -> Result<(), RunError> {
    let tracked_listing = run_git(
        worktree,
        &[
            "ls-tree",
            "--name-only",
            COMMITTED_REVISION,
            "--",
            AGENTS_FILE_NAME,
        ],
    )
    .await?;
    if tracked_listing.trim().is_empty() {
        return remove_written_agents_file(&worktree.folder);
    }

    run_git(
        worktree,
        &["checkout", COMMITTED_REVISION, "--", AGENTS_FILE_NAME],
    )
    .await?;
    Ok(())
}

fn remove_written_agents_file(worktree: &Path) -> Result<(), RunError> {
    let path = worktree.join(AGENTS_FILE_NAME);
    match fs::remove_file(&path) {
        Ok(()) => Ok(()),
        Err(problem) if problem.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(source) => Err(AgentsFileError::Access { path, source }.into()),
    }
}
