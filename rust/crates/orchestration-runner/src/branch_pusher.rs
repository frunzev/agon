use std::time::Duration;

use orchestration_hub::clone_worktrees::CloneWorktree;
use thiserror::Error;
use tokio::time::sleep;

use crate::git_command::{
    CHECKED_OUT_COMMIT, GitError, push_to_origin, run_git,
};

pub const PUSH_LIMIT: Duration = Duration::from_mins(30);

const BRANCH_REFERENCE_PREFIX: &str = "refs/heads/";
const SECONDS_PER_MINUTE: u64 = 60;

#[derive(Debug, Error)]
pub enum PushProblem {
    #[error("the step was stopped")]
    Stopped,
    #[error(
        "the push took longer than {} minutes; its commits stay in the folder \
         of this task and go along with the next push",
        .0.as_secs() / SECONDS_PER_MINUTE
    )]
    TooSlow(Duration),
    #[error(transparent)]
    Refused(#[from] GitError),
}

pub trait BranchPusher: Send + Sync + 'static {
    fn push_branch(
        &self,
        worktree: &CloneWorktree,
        commit: &str,
        branch: &str,
    ) -> impl Future<Output = Result<(), GitError>> + Send;
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GitBranchPusher;

impl BranchPusher for GitBranchPusher {
    async fn push_branch(
        &self,
        worktree: &CloneWorktree,
        commit: &str,
        branch: &str,
    ) -> Result<(), GitError> {
        let refspec = format!("{commit}:{BRANCH_REFERENCE_PREFIX}{branch}");
        push_to_origin(worktree, &refspec).await
    }
}

pub async fn finish_push(
    pushing: impl Future<Output = Result<(), GitError>>,
    limit: Duration,
    stopped: impl Future<Output = ()>,
) -> Result<(), PushProblem> {
    tokio::select! {
        pushed = pushing => Ok(pushed?),
        () = sleep(limit) => Err(PushProblem::TooSlow(limit)),
        () = stopped => Err(PushProblem::Stopped),
    }
}

pub(crate) async fn read_checked_out_commit(
    worktree: &CloneWorktree,
) -> Result<String, GitError> {
    let commit = run_git(worktree, &["rev-parse", CHECKED_OUT_COMMIT]).await?;
    Ok(commit.trim().to_owned())
}
