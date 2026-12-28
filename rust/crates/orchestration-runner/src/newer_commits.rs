use orchestration_hub::clone_worktrees::CloneWorktree;
use thiserror::Error;

use crate::agents_file::AGENTS_FILE_NAME;
use crate::approval_notes::{describe_push_place, shorten_reason};
use crate::branch_fetching::BranchFetchProblem;
use crate::change_staging::exclude_path;
use crate::git_command::{CHECKED_OUT_COMMIT, GitError, REMOTE_NAME, run_git};
use crate::unpushed_commits::{NOTED_SERVER_BRANCHES, has_commits_beyond};
use crate::working_steps::WorkingSteps;

const NEWER_COMMITS_HEADING: &str = "## Newer commits";
const CHANGE_SEPARATOR: char = '\0';
const NESTED_REPOSITORY_ENDING: char = '/';

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NewerCommits {
    NoneFound,
    Taken,
}

#[derive(Debug, Error)]
pub enum NewerCommitsProblem {
    #[error(transparent)]
    NotFetched(BranchFetchProblem),
    #[error("another step is still working in the same folder")]
    FolderInUse,
    #[error("the folder has commits that are not there")]
    OwnCommits,
    #[error("the folder still holds older changes that were never pushed")]
    TakenUnderOldChanges,
    #[error(transparent)]
    Git(#[from] GitError),
}

pub async fn take_newer_commits(
    worktree: &CloneWorktree,
    branch: &str,
    steps_in_folder: &WorkingSteps,
) -> Result<NewerCommits, NewerCommitsProblem> {
    let finding = find_newer_commit(worktree, branch, CHECKED_OUT_COMMIT);
    let Some(newer_commit) = finding.await? else {
        return Ok(NewerCommits::NoneFound);
    };
    if !steps_in_folder.is_idle() {
        return Err(NewerCommitsProblem::FolderInUse);
    }
    let task_branch = format!("refs/heads/{branch}");
    let own_tips = [CHECKED_OUT_COMMIT, task_branch.as_str()];
    if has_commits_beyond(worktree, &own_tips, NOTED_SERVER_BRANCHES).await? {
        return Err(NewerCommitsProblem::OwnCommits);
    }

    let has_old_changes = has_open_changes(worktree).await?;
    let moving = [
        "switch",
        "--quiet",
        "--no-overwrite-ignore",
        "-C",
        branch,
        &newer_commit,
    ];
    run_git(worktree, &moving).await?;
    if has_old_changes {
        return Err(NewerCommitsProblem::TakenUnderOldChanges);
    }
    Ok(NewerCommits::Taken)
}

async fn find_newer_commit(
    worktree: &CloneWorktree,
    branch: &str,
    known_commit: &str,
) -> Result<Option<String>, GitError> {
    let pushed_branch = format!("refs/remotes/{REMOTE_NAME}/{branch}");
    let missing_there = format!("--no-merged={known_commit}");
    let finding = [
        "for-each-ref",
        "--format=%(objectname)",
        &missing_there,
        &pushed_branch,
    ];
    let newer_commit = run_git(worktree, &finding).await?;
    if newer_commit.is_empty() {
        return Ok(None);
    }
    Ok(Some(newer_commit.trim().to_owned()))
}

async fn has_open_changes(worktree: &CloneWorktree) -> Result<bool, GitError> {
    let agents_file = exclude_path(AGENTS_FILE_NAME);
    let listing = [
        "status",
        "--porcelain",
        "-z",
        "--untracked-files=all",
        "--ignore-submodules=all",
        "--",
        ".",
        &agents_file,
    ];
    let open_changes = run_git(worktree, &listing).await?;
    Ok(open_changes
        .split_terminator(CHANGE_SEPARATOR)
        .any(|change| !change.ends_with(NESTED_REPOSITORY_ENDING)))
}

#[must_use]
pub fn describe_missed_commits(
    branch: &str,
    repository_address: &str,
    problem: &NewerCommitsProblem,
) -> String {
    let miss = match problem {
        NewerCommitsProblem::NotFetched(_) => {
            "could not look for newer commits"
        }
        NewerCommitsProblem::TakenUnderOldChanges => "took the newest commits",
        _ => "works without the newest commits",
    };
    let place = describe_push_place(repository_address);
    let reason = shorten_reason(problem);
    format!("This step {miss} of {branch} in {place}: {reason}")
}

#[must_use]
pub fn compose_newer_commits_section(
    branch: &str,
    repository_folder: &str,
    problem: &NewerCommitsProblem,
) -> String {
    let request = match problem {
        NewerCommitsProblem::NotFetched(_) => format!(
            "The newest commits of {branch} could not be fetched, so \
             {repository_folder}/ may be older than the pushed code. Say so \
             in your answer."
        ),
        NewerCommitsProblem::FolderInUse => format!(
            "{REMOTE_NAME}/{branch} has commits that {repository_folder}/ \
             lacks. Another agent works in that folder too, so do not merge \
             them: read them with git where you need them, and commit only \
             your own changes. If a push is refused, leave it: the runner \
             merges both before it pushes."
        ),
        NewerCommitsProblem::TakenUnderOldChanges => format!(
            "{repository_folder}/ has the newest commits of \
             {REMOTE_NAME}/{branch}. {}",
            ask_to_look_at_old_changes(repository_folder)
        ),
        _ => format!(
            "{REMOTE_NAME}/{branch} has commits that {repository_folder}/ \
             lacks. Merge {REMOTE_NAME}/{branch} there before you do \
             anything else. {}",
            ask_to_look_at_old_changes(repository_folder)
        ),
    };
    format!("{NEWER_COMMITS_HEADING}\n{request}")
}

fn ask_to_look_at_old_changes(repository_folder: &str) -> String {
    format!(
        "Open changes in {repository_folder}/ were there before you started \
         and were never pushed: look at them first, keep what the task still \
         needs and set the rest aside with git stash, so that nothing is lost."
    )
}
