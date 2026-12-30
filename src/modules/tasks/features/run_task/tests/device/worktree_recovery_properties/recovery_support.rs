use std::fs;
use std::path::Path;

use agon_modules::tasks::{PreparedWorkspace, WorktreePlan, create_worktrees};
use agon_shared::git::CloneLocks;

use crate::support::git_support::commit_file;
use crate::support::hub_files_and_terminal_properties::held_folders::to_case_error;
use crate::support::text_and_worktree_properties::worktree_folders::{
    CaseResult, git,
};

pub type CreationAttempt = Result<PreparedWorkspace, String>;

pub const RECOVERED_TASK: u128 = 0x5151_0000_0000_4000_8000_0000_0000_0051;

pub fn commit_work(
    worktree: &Path,
    file_name: &str,
    note: &str,
) -> CaseResult<String> {
    commit_file(worktree, file_name, note).map_err(to_case_error)?;
    git(worktree, &["rev-parse", "HEAD"])
}

pub fn delete_by_hand(folder: &Path) -> CaseResult<()> {
    fs::remove_dir_all(folder).map_err(to_case_error)
}

pub fn read_text(path: &Path) -> CaseResult<String> {
    fs::read_to_string(path).map_err(to_case_error)
}

pub fn branch_commit(plan: &WorktreePlan, index: usize) -> CaseResult<String> {
    let cached_clone = &plan.repositories[index].cached_clone;
    git(cached_clone, &["rev-parse", &plan.branch])
}

pub fn head_commit(worktree: &Path) -> CaseResult<String> {
    git(worktree, &["rev-parse", "HEAD"])
}

pub fn try_create(plan: &WorktreePlan) -> CreationAttempt {
    let creation = create_worktrees(plan, &CloneLocks::default());
    creation.map_err(|problem| problem.to_string())
}
