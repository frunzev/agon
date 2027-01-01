use agon_shared::git::{GitError, WorktreeError};
use agon_shared::processes::{GuardProblem, SupervisorError};
use thiserror::Error;
use tokio::task::JoinError;

use super::runner_server::ServerError;
use crate::agents::{AgentsFileError, StepCommandError, SubscriptionProblem};
use crate::projects::{BranchFetchProblem, PushProblem};
use crate::tasks::features::run_task::{
    AssignmentProblem, OutcomeProblem, SandboxCopyError, TimeLimitReached,
    UnfinishedWorkError, WorktreeProblem,
};

#[derive(Debug, Error)]
pub enum RunError {
    #[error(transparent)]
    Assignment(#[from] AssignmentProblem),
    #[error(transparent)]
    WorktreePlan(#[from] WorktreeProblem),
    #[error("could not create the worktree: {0}")]
    Worktree(#[from] WorktreeError),
    #[error(transparent)]
    AgentsFile(#[from] AgentsFileError),
    #[error(transparent)]
    Command(#[from] StepCommandError),
    #[error(transparent)]
    Process(#[from] SupervisorError),
    #[error(transparent)]
    Server(#[from] ServerError),
    #[error(transparent)]
    Git(#[from] GitError),
    #[error(transparent)]
    Outcome(#[from] OutcomeProblem),
    #[error("could not commit the changes left in {repository}: {source}")]
    ChangesNotCommitted {
        repository: String,
        #[source]
        source: GitError,
    },
    #[error(
        "could not ask the git server which commits it has, so nothing was \
         pushed and the commits stay in the folder of this task: {0}"
    )]
    GitServerNotAsked(BranchFetchProblem),
    #[error(
        "the commits to push are not the ones that were shown, so nothing was \
         pushed and they stay in the folder of this task"
    )]
    OtherCommitsThanShown,
    #[error("{refusal}; looking for newer commits failed too: {problem}")]
    PushRefused {
        refusal: GitError,
        problem: BranchFetchProblem,
    },
    #[error(transparent)]
    PushNotFinished(PushProblem),
    #[error("could not merge the commits pushed to {branch}: {source}")]
    PushedCommitsNotMerged {
        branch: String,
        #[source]
        source: GitError,
    },
    #[error("a background task stopped unexpectedly: {0}")]
    BackgroundTask(#[from] JoinError),
    #[error("this runner does not offer where the task's agents run")]
    PlaceNotOffered,
    #[error("could not note where the task's agents run: {0}")]
    PlaceNotNoted(std::io::Error),
    #[error("the step was stopped")]
    Stopped,
    #[error(transparent)]
    Subscription(#[from] SubscriptionProblem),
    #[error("the agent stopped reading what the runner sends it")]
    AgentInputClosed,
    #[error("could not continue the unfinished work: {0}")]
    UnfinishedWork(#[from] UnfinishedWorkError),
    #[error(transparent)]
    Guard(#[from] GuardProblem),
    #[error("could not limit which sites the agent reaches: {0}")]
    NetworkNotLimited(std::io::Error),
    #[error("the sandbox could not be opened: {0}")]
    SandboxNotOpened(std::io::Error),
    #[error(transparent)]
    SandboxCopy(#[from] SandboxCopyError),
    #[error(transparent)]
    TimeLimit(#[from] TimeLimitReached),
}
