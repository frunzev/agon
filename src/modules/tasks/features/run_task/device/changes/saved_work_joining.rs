use std::fs;
use std::path::Path;

use agon_shared::git::{
    CloneWorktree, GitError, locate_live_index, run_git_with_index,
};

use super::change_staging::{copy_with_its_time, stage_changes};
use super::patch_text::write_patch_text;
use super::uncommitted_changes::run_git_as_committer;
use super::unfinished_work::{
    PATCH_WRITING, UnfinishedWorkError, apply_repository_patch,
    name_file_beside_clone,
};
use crate::tasks::features::run_task::WorkingSteps;

const JOINED_INDEX_NAME: &str = "agon-joined-work-index";
const STARTED_TREE: &str = "HEAD^{tree}";
const SNAPSHOT_SUBJECT: &str = "-magon";

pub async fn join_saved_patch(
    worktree: &CloneWorktree,
    saved_patch: &Path,
    steps_in_folder: &WorkingSteps,
) -> Result<(), UnfinishedWorkError> {
    let live_index = locate_live_index(worktree)?;
    let joined_index = name_file_beside_clone(worktree, JOINED_INDEX_NAME)?;
    copy_with_its_time(&live_index, &joined_index)?;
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
    let own_tree = own_tree.trim();

    let saved_patch = saved_patch.display().to_string();
    let joining = [
        "apply",
        "--3way",
        "--cached",
        "--whitespace=nowarn",
        &saved_patch,
    ];
    let joined = run_git_with_index(worktree, joined_index, &joining).await;
    if joined.is_err() {
        merge_saved_patch(worktree, joined_index, own_tree, &saved_patch)
            .await?;
    }

    let mut patch_writing = PATCH_WRITING.to_vec();
    patch_writing.push(own_tree);
    let missing_changes =
        run_git_with_index(worktree, joined_index, &patch_writing).await?;
    Ok(write_patch_text(missing_changes))
}

async fn merge_saved_patch(
    worktree: &CloneWorktree,
    joined_index: &Path,
    own_tree: &str,
    saved_patch: &str,
) -> Result<(), GitError> {
    let with_saved_work = [
        ["read-tree", STARTED_TREE].as_slice(),
        &["apply", "--cached", "--whitespace=nowarn", saved_patch],
    ];
    for arguments in with_saved_work {
        run_git_with_index(worktree, joined_index, arguments).await?;
    }
    let saved_tree =
        run_git_with_index(worktree, joined_index, &["write-tree"]).await?;
    let saved_tree = String::from_utf8_lossy(&saved_tree);

    let start = take_snapshot(worktree, STARTED_TREE, &[]).await?;
    let parent = ["-p", start.trim()];
    let own = take_snapshot(worktree, own_tree, &parent).await?;
    let saved = take_snapshot(worktree, saved_tree.trim(), &parent).await?;
    let merging = ["merge-tree", "--write-tree", own.trim(), saved.trim()];
    let merged_tree = run_git_as_committer(worktree, &merging).await?;
    let reading = ["read-tree", merged_tree.trim()];
    run_git_with_index(worktree, joined_index, &reading).await?;
    Ok(())
}

async fn take_snapshot(
    worktree: &CloneWorktree,
    tree: &str,
    parent: &[&str],
) -> Result<String, GitError> {
    let mut writing = vec!["commit-tree", SNAPSHOT_SUBJECT, tree];
    writing.extend(parent);
    run_git_as_committer(worktree, &writing).await
}
