use orchestration_hub::clone_worktrees::CloneWorktree;

use crate::git_command::{GitError, run_git, run_git_with_input};

pub(crate) const NOTED_SERVER_BRANCHES: &str = "--remotes=origin";

const COMMIT_LISTING: [&str; 10] = [
    "--shallow-file",
    "",
    "log",
    "--reverse",
    "--format=%h %s",
    "--abbrev=7",
    "--encoding=UTF-8",
    "--no-show-signature",
    "--ignore-missing",
    "--stdin",
];
const LEFT_OUT_MARK: char = '^';
const LINE_ENDING: char = '\n';

pub(crate) async fn has_commits_beyond(
    worktree: &CloneWorktree,
    commits: &[&str],
    known_commits: &str,
) -> Result<bool, GitError> {
    let mut finding = vec!["rev-list", "--max-count=1"];
    finding.extend(commits);
    finding.extend(["--not", known_commits]);
    let further_commit = run_git(worktree, &finding).await?;
    Ok(!further_commit.is_empty())
}

pub async fn list_unpushed_commits(
    worktree: &CloneWorktree,
    commit: &str,
    server_commits: &[String],
) -> Result<Vec<String>, GitError> {
    let mut left_out = String::new();
    for server_commit in server_commits {
        left_out.push(LEFT_OUT_MARK);
        left_out.push_str(server_commit);
        left_out.push(LINE_ENDING);
    }

    let mut listing = COMMIT_LISTING.to_vec();
    listing.push(commit);
    let listed = run_git_with_input(worktree, &listing, &left_out).await?;
    let mut unpushed_commits = Vec::new();
    for unpushed_commit in listed.lines() {
        unpushed_commits.push(unpushed_commit.to_string());
    }
    Ok(unpushed_commits)
}
