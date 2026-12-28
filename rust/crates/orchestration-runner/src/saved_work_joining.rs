use std::fs;
use std::path::Path;

use orchestration_hub::clone_worktrees::CloneWorktree;

use crate::change_staging::stage_changes;
use crate::git_command::{locate_live_index, run_git_with_index};
use crate::patch_text::write_patch_text;
use crate::unfinished_work::{
    PATCH_WRITING, UnfinishedWorkError, apply_repository_patch,
    name_file_beside_clone,
};
use crate::working_steps::WorkingSteps;

const JOINED_INDEX_NAME: &str = "agon-joined-work-index";

pub async fn join_saved_patch(
    worktree: &CloneWorktree,
    saved_patch: &Path,
    steps_in_folder: &WorkingSteps,
) -> Result<(), UnfinishedWorkError> {
    let live_index = locate_live_index(worktree)?;
    let joined_index = name_file_beside_clone(worktree, JOINED_INDEX_NAME)?;
    fs::copy(&live_index, &joined_index)?;
    let reading =
        read_missing_changes(worktree, saved_patch, &joined_index).await;
    fs::remove_file(&joined_index)?;
    let missing_changes = reading?;

    if missing_changes.is_empty() {
        return Ok(());
    }
    if !steps_in_folder.is_idle() {
        return Err(UnfinishedWorkError::FolderInUse);
    }
    apply_repository_patch(worktree, &missing_changes).await
}

async fn read_missing_changes(
    worktree: &CloneWorktree,
    saved_patch: &Path,
    joined_index: &Path,
) -> Result<String, UnfinishedWorkError> {
    stage_changes(worktree, joined_index).await?;
    let tree_writing =
        run_git_with_index(worktree, joined_index, &["write-tree"]);
    let own_tree = tree_writing.await?;
    let own_tree = String::from_utf8_lossy(&own_tree);

    let saved_patch = saved_patch.display().to_string();
    let joining = [
        "apply",
        "--3way",
        "--cached",
        "--whitespace=nowarn",
        &saved_patch,
    ];
    run_git_with_index(worktree, joined_index, &joining).await?;

    let mut patch_writing = PATCH_WRITING.to_vec();
    patch_writing.push(own_tree.trim());
    let missing_changes =
        run_git_with_index(worktree, joined_index, &patch_writing).await?;
    Ok(write_patch_text(missing_changes))
}
