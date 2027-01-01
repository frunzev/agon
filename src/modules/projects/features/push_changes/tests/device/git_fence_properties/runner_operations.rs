use std::path::Path;

use agon_modules::projects;
use agon_modules::projects::{BranchPusher, GitBranchPusher};
use agon_modules::tasks::commit_uncommitted_changes;
use agon_shared::git::{CloneWorktree, GitError};
use agon_shared::policies::ProtectedFiles;
use proptest::prelude::*;
use proptest::test_runner::TestCaseError;
use tokio::runtime::Runtime;

use crate::push_changes::device::git_fence_properties::outer_guard::fail;

pub type GitOutcome<Value> = Result<Value, GitError>;

pub const CHANGE_SUBJECT: &str = "build: changes from Codex";

const TASK_BRANCH: &str = "task/fenced-push";
const GIT_FOLDER: &str = ".git";

#[derive(Clone, Copy, Debug)]
pub enum RunnerGitOperation {
    CommitChanges,
    ListUnpushedCommits,
    PushBranch,
}

pub fn operation_strategy() -> impl Strategy<Value = RunnerGitOperation> {
    prop_oneof![
        Just(RunnerGitOperation::CommitChanges),
        Just(RunnerGitOperation::ListUnpushedCommits),
        Just(RunnerGitOperation::PushBranch),
    ]
}

fn describe_checkout(folder: &Path) -> CloneWorktree {
    CloneWorktree {
        folder: folder.to_path_buf(),
        clone_git_folder: folder.join(GIT_FOLDER),
    }
}

pub fn commit_changes(folder: &Path) -> Result<GitOutcome<()>, TestCaseError> {
    let runtime = Runtime::new().map_err(fail)?;
    let checkout = describe_checkout(folder);
    let protected_files = ProtectedFiles::default();
    let committing = commit_uncommitted_changes(
        &checkout,
        CHANGE_SUBJECT,
        &protected_files,
    );
    Ok(runtime.block_on(committing).map(|_left_out| ()))
}

pub fn list_unpushed_commits(
    folder: &Path,
) -> Result<GitOutcome<Vec<String>>, TestCaseError> {
    let runtime = Runtime::new().map_err(fail)?;
    let checkout = describe_checkout(folder);
    let listing = projects::list_unpushed_commits(&checkout, "HEAD", &[]);
    Ok(runtime.block_on(listing))
}

pub fn push_task_branch(
    folder: &Path,
) -> Result<GitOutcome<()>, TestCaseError> {
    let runtime = Runtime::new().map_err(fail)?;
    let checkout = describe_checkout(folder);
    let pushing = GitBranchPusher.push_branch(&checkout, "HEAD", TASK_BRANCH);
    Ok(runtime.block_on(pushing))
}

pub fn run_operation(
    operation: RunnerGitOperation,
    folder: &Path,
) -> Result<GitOutcome<()>, TestCaseError> {
    match operation {
        RunnerGitOperation::CommitChanges => commit_changes(folder),
        RunnerGitOperation::ListUnpushedCommits => {
            let listing = list_unpushed_commits(folder)?;
            Ok(listing.map(drop))
        }
        RunnerGitOperation::PushBranch => push_task_branch(folder),
    }
}
