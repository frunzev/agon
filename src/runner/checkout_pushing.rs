use orchestration_hub::clone_worktrees::CloneWorktree;

use crate::branch_fetching::BranchFetchProblem;
use crate::branch_pusher::{
    BranchPusher, PUSH_LIMIT, PushProblem, finish_push,
};
use crate::cancellation_watch::wait_until_cancelled;
use crate::git_command::GitError;
use crate::pushed_commit_merging::merge_pushed_commits;
use crate::run_context::RunContext;
use crate::run_error::RunError;
use crate::run_workspace::RepositoryCheckout;
use crate::runner_server::RunnerServer;
use crate::server_branches::{ServerBranches, learn_server_branches};

pub(crate) async fn push_checkout<S: RunnerServer, P: BranchPusher>(
    context: &RunContext<S, P>,
    checkout: &RepositoryCheckout,
    approved_commit: &str,
) -> Result<(), RunError> {
    context
        .repository_access
        .require(context.server.as_ref(), &checkout.repository.address)
        .await?;

    let worktree = &checkout.worktree;
    let branch = &context.workspace.branch;
    let mut commit = approved_commit.to_owned();
    loop {
        let pushing = context.pusher.push_branch(worktree, &commit, branch);
        let stopped = wait_for_stop(context);
        let refusal = match finish_push(pushing, PUSH_LIMIT, stopped).await {
            Ok(()) => return Ok(()),
            Err(PushProblem::Refused(refusal)) => refusal,
            Err(PushProblem::Stopped) => return Err(RunError::Stopped),
            Err(problem) => return Err(RunError::PushNotFinished(problem)),
        };

        let answer = ask_for_server_branches(context, checkout).await;
        let merging =
            merge_newer_commits(worktree, branch, &commit, refusal, answer);
        commit = merging.await?;
    }
}

async fn merge_newer_commits(
    worktree: &CloneWorktree,
    branch: &str,
    commit: &str,
    refusal: GitError,
    answer: Result<ServerBranches, BranchFetchProblem>,
) -> Result<String, RunError> {
    let server_branches = match answer {
        Ok(server_branches) => server_branches,
        Err(BranchFetchProblem::Stopped) => return Err(RunError::Stopped),
        Err(problem) => {
            return Err(RunError::PushRefused { refusal, problem });
        }
    };
    let Some(pushed_commit) = server_branches.get(branch) else {
        return Err(refusal.into());
    };

    let merging =
        merge_pushed_commits(worktree, branch, pushed_commit, commit).await;
    let merge_commit =
        merging.map_err(|source| RunError::PushedCommitsNotMerged {
            branch: branch.to_owned(),
            source,
        })?;
    Ok(merge_commit.ok_or(refusal)?)
}

pub(crate) async fn ask_for_server_branches<
    S: RunnerServer,
    P: BranchPusher,
>(
    context: &RunContext<S, P>,
    checkout: &RepositoryCheckout,
) -> Result<ServerBranches, BranchFetchProblem> {
    let stopped = wait_for_stop(context);
    learn_server_branches(&checkout.cached_clone, PUSH_LIMIT, stopped).await
}

async fn wait_for_stop<S: RunnerServer, P: BranchPusher>(
    context: &RunContext<S, P>,
) {
    wait_until_cancelled(
        context.server.as_ref(),
        &context.step_in_work,
        context.cancellation_check_interval,
    )
    .await;
}
