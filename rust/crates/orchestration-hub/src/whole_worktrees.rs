use std::path::Path;

use crate::clone_worktrees::WORKTREE_RECORDS_FOLDER;
use crate::command_specification::CommandSpecification;
use crate::folder_entries::list_folder_entries;
use crate::folder_removal::{remove_empty_folder, remove_file, remove_folder};
use crate::held_work::read_folder_error;
use crate::whole_clones::name_unique_folder;
use crate::workspace_mounts::GIT_DIRECTORY_NAME;
use crate::worktree_commands::{
    add_kept_branch_worktree_command, add_worktree_command,
    continue_pushed_branch_command, find_pushed_branch_command,
    find_unpushed_commit_command, list_task_branches_command,
    move_worktree_command, prune_worktrees_command,
};
use crate::worktree_plan::RepositoryWorktreePlan;
use crate::worktrees::{
    WorktreeError, has_git_output, read_git_output, run_git,
};

const FILES_THAT_KEEP_A_RECORD: [&str; 2] = ["gitdir", "locked"];

pub(crate) fn add_task_worktree(
    repository: &RepositoryWorktreePlan,
    branch: &str,
) -> Result<(), WorktreeError> {
    let cached_clone = &repository.cached_clone;
    let place = &repository.worktree;
    remove_empty_folder(place)?;
    remove_cut_off_worktrees(repository)?;
    run_git(&prune_worktrees_command(cached_clone))?;

    let unfinished_worktrees = &repository.unfinished_worktrees;
    let worktree = unfinished_worktrees.join(name_unique_folder());
    run_git(&choose_adding_command(repository, branch, &worktree)?)?;
    run_git(&move_worktree_command(cached_clone, &worktree, place))?;
    remove_folder(unfinished_worktrees)
}

fn remove_cut_off_worktrees(
    repository: &RepositoryWorktreePlan,
) -> Result<(), WorktreeError> {
    let git_folder = repository.cached_clone.join(GIT_DIRECTORY_NAME);
    let records = git_folder.join(WORKTREE_RECORDS_FOLDER);
    let unfinished_worktrees = &repository.unfinished_worktrees;
    let cut_off_worktrees = list_folder_entries(unfinished_worktrees)
        .map_err(|source| read_folder_error(unfinished_worktrees, source))?;

    for cut_off_worktree in cut_off_worktrees {
        let record = records.join(cut_off_worktree.file_name());
        for file_name in FILES_THAT_KEEP_A_RECORD {
            remove_file(&record.join(file_name))?;
        }
    }
    let _an_older_git_may_still_write = remove_folder(unfinished_worktrees);
    Ok(())
}

fn choose_adding_command(
    repository: &RepositoryWorktreePlan,
    branch: &str,
    worktree: &Path,
) -> Result<CommandSpecification, WorktreeError> {
    let cached_clone = &repository.cached_clone;
    let task_branches =
        read_git_output(&list_task_branches_command(cached_clone))?;
    let is_branch_kept = task_branches.lines().any(|listed| listed == branch);
    let is_branch_pushed =
        has_git_output(&find_pushed_branch_command(cached_clone, branch))?;
    let has_unpushed_commit = is_branch_kept
        && is_branch_pushed
        && has_git_output(&find_unpushed_commit_command(
            cached_clone,
            branch,
        ))?;

    if is_branch_pushed && !has_unpushed_commit {
        return Ok(continue_pushed_branch_command(
            cached_clone,
            branch,
            worktree,
        ));
    }
    if is_branch_kept {
        return Ok(add_kept_branch_worktree_command(
            cached_clone,
            branch,
            worktree,
        ));
    }
    Ok(add_worktree_command(
        cached_clone,
        branch,
        worktree,
        &repository.default_branch,
    ))
}
