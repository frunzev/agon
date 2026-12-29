use std::collections::BTreeMap;
use std::path::Path;
use std::time::Duration;

use orchestration_hub::git_folder_escapes::refuse_git_folder_escapes;
use orchestration_hub::workspace_mounts::GIT_DIRECTORY_NAME;
use orchestration_hub::worktree_commands::{
    fetch_server_commits_command, list_server_branches_command,
};

use crate::branch_fetching::{
    BranchFetchProblem, ask_git_server, finish_in_time,
};

const COLUMN_SEPARATOR: char = '\t';
const BRANCH_REFERENCE_PREFIX: &str = "refs/heads/";
const COMMIT_ID_LENGTHS: [usize; 2] = [40, 64];

pub type ServerBranches = BTreeMap<String, String>;

pub async fn learn_server_branches(
    cached_clone: &Path,
    limit: Duration,
    stopped: impl Future<Output = ()>,
) -> Result<ServerBranches, BranchFetchProblem> {
    finish_in_time(list_and_fetch(cached_clone), limit, stopped).await
}

async fn list_and_fetch(
    cached_clone: &Path,
) -> Result<ServerBranches, BranchFetchProblem> {
    refuse_git_folder_escapes(&cached_clone.join(GIT_DIRECTORY_NAME))?;

    let listing = list_server_branches_command(cached_clone);
    let answer = ask_git_server(&listing, &[]).await?;
    let server_branches = read_server_branches(&answer);

    let named_commits: Vec<String> =
        server_branches.values().cloned().collect();
    let fetching = fetch_server_commits_command(cached_clone);
    ask_git_server(&fetching, &named_commits).await?;
    Ok(server_branches)
}

#[must_use]
pub fn read_server_branches(answer: &str) -> ServerBranches {
    let mut server_branches = ServerBranches::new();
    for line in answer.lines() {
        let Some((commit, reference)) = line.split_once(COLUMN_SEPARATOR)
        else {
            continue;
        };
        let named_branch = reference.strip_prefix(BRANCH_REFERENCE_PREFIX);
        if let Some(branch) = named_branch
            && is_commit_id(commit)
        {
            server_branches.insert(branch.to_owned(), commit.to_owned());
        }
    }
    server_branches
}

fn is_commit_id(text: &str) -> bool {
    COMMIT_ID_LENGTHS.contains(&text.len())
        && text.bytes().all(|byte| byte.is_ascii_hexdigit())
}
