use std::path::Path;

use crate::branch_names::TASK_BRANCH_PREFIX;
use crate::command_specification::CommandSpecification;
use crate::guarded_git::{guard_git, name_git_folders};
use crate::workspace_mounts::GIT_DIRECTORY_NAME;

const GIT_PROGRAM: &str = "git";
const REMOTE_NAME: &str = "origin";
const BRANCH_REFERENCE_PREFIX: &str = "refs/heads/";

#[must_use]
pub fn clone_command(
    clone_url: &str,
    destination: &Path,
) -> CommandSpecification {
    let destination = destination.display().to_string();
    git_command(
        None,
        &["clone", "--no-checkout", "--", clone_url, &destination],
    )
}

pub(crate) fn find_any_commit_command(clone: &Path) -> CommandSpecification {
    git_command(
        Some(clone),
        &["rev-list", "--max-count=1", "--ignore-missing", "--all"],
    )
}

pub(crate) fn fetch_command(cached_clone: &Path) -> CommandSpecification {
    git_command(Some(cached_clone), &["fetch", "--prune", REMOTE_NAME])
}

#[must_use]
pub fn fetch_task_branch_command(
    cached_clone: &Path,
    branch: &str,
) -> CommandSpecification {
    let pushed_branch = name_pushed_branch(branch);
    let task_branch =
        format!("+{BRANCH_REFERENCE_PREFIX}{branch}*:{pushed_branch}*");
    git_command(
        Some(cached_clone),
        &[
            "fetch",
            "--quiet",
            "--no-prune",
            "--no-tags",
            REMOTE_NAME,
            &task_branch,
        ],
    )
}

#[must_use]
pub fn list_server_branches_command(
    cached_clone: &Path,
) -> CommandSpecification {
    git_command(Some(cached_clone), &["ls-remote", "--heads", REMOTE_NAME])
}

#[must_use]
pub fn fetch_server_commits_command(
    cached_clone: &Path,
) -> CommandSpecification {
    git_command(
        Some(cached_clone),
        &[
            "fetch",
            "--quiet",
            "--no-tags",
            "--no-write-fetch-head",
            "--stdin",
            REMOTE_NAME,
        ],
    )
}

#[must_use]
pub fn add_worktree_command(
    cached_clone: &Path,
    branch: &str,
    worktree: &Path,
    default_branch: &str,
) -> CommandSpecification {
    let worktree = worktree.display().to_string();
    let starting_point = format!("{REMOTE_NAME}/{default_branch}");
    git_command(
        Some(cached_clone),
        &[
            "worktree",
            "add",
            "--no-track",
            "-b",
            branch,
            &worktree,
            &starting_point,
        ],
    )
}

#[must_use]
pub fn add_kept_branch_worktree_command(
    cached_clone: &Path,
    branch: &str,
    worktree: &Path,
) -> CommandSpecification {
    let worktree = worktree.display().to_string();
    git_command(Some(cached_clone), &["worktree", "add", &worktree, branch])
}

pub(crate) fn continue_pushed_branch_command(
    cached_clone: &Path,
    branch: &str,
    worktree: &Path,
) -> CommandSpecification {
    let worktree = worktree.display().to_string();
    let pushed_branch = name_pushed_branch(branch);
    git_command(
        Some(cached_clone),
        &[
            "worktree",
            "add",
            "--no-track",
            "-B",
            branch,
            &worktree,
            &pushed_branch,
        ],
    )
}

#[must_use]
pub fn move_worktree_command(
    cached_clone: &Path,
    worktree: &Path,
    place: &Path,
) -> CommandSpecification {
    let worktree = worktree.display().to_string();
    let place = place.display().to_string();
    git_command(Some(cached_clone), &["worktree", "move", &worktree, &place])
}

pub(crate) fn find_pushed_branch_command(
    cached_clone: &Path,
    branch: &str,
) -> CommandSpecification {
    let pushed_branch = name_pushed_branch(branch);
    git_command(Some(cached_clone), &["for-each-ref", &pushed_branch])
}

pub(crate) fn find_unpushed_commit_command(
    cached_clone: &Path,
    branch: &str,
) -> CommandSpecification {
    let pushed_branch = name_pushed_branch(branch);
    let unpushed_commits =
        format!("{pushed_branch}..{BRANCH_REFERENCE_PREFIX}{branch}");
    git_command(
        Some(cached_clone),
        &["rev-list", "--max-count=1", &unpushed_commits, "--"],
    )
}

fn name_pushed_branch(branch: &str) -> String {
    format!("refs/remotes/{REMOTE_NAME}/{branch}")
}

pub(crate) fn delete_branch_command(
    cached_clone: &Path,
    branch: &str,
) -> CommandSpecification {
    let reference = format!("{BRANCH_REFERENCE_PREFIX}{branch}");
    git_command(
        Some(cached_clone),
        &["update-ref", "--no-deref", "-d", &reference],
    )
}

pub(crate) fn list_task_branches_command(
    cached_clone: &Path,
) -> CommandSpecification {
    let pattern = format!("{BRANCH_REFERENCE_PREFIX}{TASK_BRANCH_PREFIX}");
    git_command(
        Some(cached_clone),
        &["for-each-ref", "--format=%(refname:lstrip=2)", &pattern],
    )
}

pub(crate) fn list_worktrees_command(
    cached_clone: &Path,
) -> CommandSpecification {
    git_command(Some(cached_clone), &["worktree", "list", "--porcelain"])
}

pub(crate) fn prune_worktrees_command(
    cached_clone: &Path,
) -> CommandSpecification {
    git_command(Some(cached_clone), &["worktree", "prune"])
}

fn git_command(
    cached_clone: Option<&Path>,
    arguments: &[&str],
) -> CommandSpecification {
    let mut environment = guard_git();
    if let Some(cached_clone) = cached_clone {
        let git_folder = cached_clone.join(GIT_DIRECTORY_NAME);
        environment.extend(name_git_folders(&git_folder, &git_folder));
    }
    CommandSpecification {
        program: GIT_PROGRAM.to_string(),
        arguments: arguments.iter().map(ToString::to_string).collect(),
        environment,
        working_directory: cached_clone.map(Path::to_path_buf),
    }
}
