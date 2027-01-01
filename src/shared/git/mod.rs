mod clone_locks;
mod clone_worktrees;
mod folder_entries;
mod git_command;
mod git_data;
mod git_folder_escapes;
mod git_settings;
mod guarded_git;
mod worktree_git;

pub use clone_locks::CloneLocks;
pub use clone_worktrees::{CloneWorktree, WORKTREE_RECORDS_FOLDER};
pub use folder_entries::list_folder_entries;
pub use git_command::{
    ARGUMENT_SEPARATOR, CHECKED_OUT_COMMIT, GitError, REMOTE_NAME,
    describe_git, feed_git_with_index, find_own_git_folder, finish_git,
    locate_live_index, prepare_git, run_git, run_git_with_index,
    run_git_with_input,
};
pub use git_data::{GIT_DIRECTORY_NAME, is_git_data};
pub use git_folder_escapes::{GitFolderProblem, refuse_git_folder_escapes};
pub use git_settings::{
    PROTECTED_GIT_SETTINGS, make_git_settings_protectable,
};
pub use guarded_git::{
    GitEnvironment, guard_git, guard_git_push, name_git_folders,
};
pub use worktree_git::{
    WorktreeError, has_git_output, read_git_output, run_worktree_git,
};
