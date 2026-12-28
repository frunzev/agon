use orchestration_hub::local_process_guard::GuardProblem;
use orchestration_hub::process_supervisor::SupervisorError;
use orchestration_hub::worktree_plan::WorktreeProblem;
use orchestration_hub::worktrees::WorktreeError;
use thiserror::Error;
use tokio::task::JoinError;

use crate::agents_file::AgentsFileError;
use crate::branch_fetching::BranchFetchProblem;
use crate::branch_pusher::PushProblem;
use crate::git_command::GitError;
use crate::runner_server::ServerError;
use crate::step_command::StepCommandError;
use crate::step_outcome::OutcomeProblem;
use crate::step_plan::AssignmentProblem;
use crate::subscription_sandbox::SubscriptionProblem;
use crate::time_limit::TimeLimitReached;
use crate::unfinished_work::UnfinishedWorkError;

#[derive(Debug, Error)]
pub(crate) enum RunError {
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
    #[error(transparent)]
    TimeLimit(#[from] TimeLimitReached),
    #[error("could not hide the files agents can't read: {0}")]
    ProtectedFilesNotHidden(std::io::Error),
}
