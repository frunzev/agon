use orchestration_hub::clone_worktrees::CloneWorktree;

use crate::git_command::{GitError, push_to_origin};

const CHECKED_OUT_COMMIT: &str = "HEAD";
const BRANCH_REFERENCE_PREFIX: &str = "refs/heads/";

pub trait BranchPusher: Send + Sync + 'static {
    fn push_branch(
        &self,
        worktree: &CloneWorktree,
        branch: &str,
    ) -> impl Future<Output = Result<(), GitError>> + Send;
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GitBranchPusher;

impl BranchPusher for GitBranchPusher {
    async fn push_branch(
        &self,
        worktree: &CloneWorktree,
        branch: &str,
    ) -> Result<(), GitError> {
        let refspec =
            format!("{CHECKED_OUT_COMMIT}:{BRANCH_REFERENCE_PREFIX}{branch}");
        push_to_origin(worktree, &refspec).await
    }
}
