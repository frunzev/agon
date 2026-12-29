use chrono::Utc;
use orchestration_core::approval::{ApprovalAction, ApprovalDecision};
use orchestration_core::run::ChatAuthor;
use orchestration_core::workspace::AgentAccess;
use orchestration_hub::clone_worktrees::CloneWorktree;

use crate::approval_asking::{ApprovalOutcome, ask_for_approval};
use crate::approval_notes::{
    describe_automatic_push, describe_denied_push, describe_left_commits,
    describe_push, note_in_log,
};
use crate::branch_fetching::BranchFetchProblem;
use crate::branch_pusher::{BranchPusher, read_checked_out_commit};
use crate::checkout_pushing::{ask_for_server_branches, push_checkout};
use crate::git_command::CHECKED_OUT_COMMIT;
use crate::push_decision::{PushDecision, decide_push};
use crate::run_context::RunContext;
use crate::run_error::RunError;
use crate::run_events::{chat_appended, post_run_events};
use crate::run_workspace::RepositoryCheckout;
use crate::runner_server::RunnerServer;
use crate::step_plan::StepPlan;
use crate::unpushed_commits::{
    NOTED_SERVER_BRANCHES, has_commits_beyond, list_unpushed_commits,
};

type PushDescription = fn(usize, &str, &str) -> String;

struct ShownPush<'a> {
    newest_commit: &'a str,
    commits: Vec<String>,
    server_commits: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Publishing {
    Completed,
    Cancelled,
}

pub(crate) async fn publish_commits<S: RunnerServer, P: BranchPusher>(
    context: &RunContext<S, P>,
    step: &StepPlan,
) -> Result<Publishing, RunError> {
    for checkout in &context.workspace.checkouts {
        let publishing = publish_checkout(context, step, checkout).await?;
        if publishing == Publishing::Cancelled {
            return Ok(Publishing::Cancelled);
        }
    }
    Ok(Publishing::Completed)
}

async fn publish_checkout<S: RunnerServer, P: BranchPusher>(
    context: &RunContext<S, P>,
    step: &StepPlan,
    checkout: &RepositoryCheckout,
) -> Result<Publishing, RunError> {
    let worktree = &checkout.worktree;
    let mut commit = read_checked_out_commit(worktree).await?;
    loop {
        let publishing = publish_commit(context, step, checkout, &commit);
        let conflict = match publishing.await {
            Err(problem @ RunError::PushedCommitsNotMerged { .. }) => problem,
            ending => return ending,
        };

        let newest_commit = read_checked_out_commit(worktree).await?;
        if newest_commit == commit {
            return Err(conflict);
        }
        log_push(context, step, &conflict.to_string()).await?;
        commit = newest_commit;
    }
}

async fn publish_commit<S: RunnerServer, P: BranchPusher>(
    context: &RunContext<S, P>,
    step: &StepPlan,
    checkout: &RepositoryCheckout,
    commit: &str,
) -> Result<Publishing, RunError> {
    let worktree = &checkout.worktree;
    let is_read_only =
        checkout.repository.agent_access == AgentAccess::ReadOnly;
    let has_own_work =
        has_commits_beyond(worktree, &[commit], NOTED_SERVER_BRANCHES).await?;
    if is_read_only || !has_own_work {
        return Ok(Publishing::Completed);
    }

    let server_commits = read_server_commits(context, checkout).await?;
    let commits =
        list_unpushed_commits(worktree, commit, &server_commits).await?;
    let decision = decide_push(
        step.approval_policy,
        &checkout.repository,
        &context.workspace.branch,
        &commits,
    );
    let push = ShownPush {
        newest_commit: commit,
        commits,
        server_commits,
    };
    match decision {
        PushDecision::KeepLocal => Ok(Publishing::Completed),
        PushDecision::PushNow => {
            let describe = describe_automatic_push;
            push_shown_commits(context, step, checkout, &push, describe)
                .await?;
            Ok(Publishing::Completed)
        }
        PushDecision::AskFirst(action) => {
            ask_then_push(context, step, checkout, &push, action).await
        }
    }
}

async fn read_server_commits<S: RunnerServer, P: BranchPusher>(
    context: &RunContext<S, P>,
    checkout: &RepositoryCheckout,
) -> Result<Vec<String>, RunError> {
    match ask_for_server_branches(context, checkout).await {
        Ok(server_branches) => Ok(server_branches.into_values().collect()),
        Err(BranchFetchProblem::Stopped) => Err(RunError::Stopped),
        Err(problem) => Err(RunError::GitServerNotAsked(problem)),
    }
}

async fn ask_then_push<S: RunnerServer, P: BranchPusher>(
    context: &RunContext<S, P>,
    step: &StepPlan,
    checkout: &RepositoryCheckout,
    push: &ShownPush<'_>,
    action: ApprovalAction,
) -> Result<Publishing, RunError> {
    let outcome = ask_for_approval(context, &step.name, action).await?;
    let ApprovalOutcome::Decided(decision) = outcome else {
        return Ok(Publishing::Cancelled);
    };

    match decision {
        ApprovalDecision::Approved => {
            let describe = describe_push;
            push_shown_commits(context, step, checkout, push, describe)
                .await?;
        }
        ApprovalDecision::Denied => {
            report_denied_push(context, checkout).await?;
        }
    }
    Ok(Publishing::Completed)
}

async fn push_shown_commits<S: RunnerServer, P: BranchPusher>(
    context: &RunContext<S, P>,
    step: &StepPlan,
    checkout: &RepositoryCheckout,
    push: &ShownPush<'_>,
    describe: PushDescription,
) -> Result<(), RunError> {
    let worktree = &checkout.worktree;
    let is_still_open = has_commits_beyond(
        worktree,
        &[push.newest_commit],
        NOTED_SERVER_BRANCHES,
    )
    .await?;
    if !is_still_open {
        return Ok(());
    }

    refuse_unshown_commits(worktree, push).await?;
    push_checkout(context, checkout, push.newest_commit).await?;
    let branch = &context.workspace.branch;
    let address = &checkout.repository.address;
    let push_note = describe(push.commits.len(), branch, address);
    log_push(context, step, &push_note).await?;

    let mut server_commits = push.server_commits.clone();
    server_commits.push(push.newest_commit.to_owned());
    let left_commits =
        list_unpushed_commits(worktree, CHECKED_OUT_COMMIT, &server_commits)
            .await?;
    if !left_commits.is_empty() {
        let left_note =
            describe_left_commits(left_commits.len(), branch, address);
        log_push(context, step, &left_note).await?;
    }
    Ok(())
}

async fn refuse_unshown_commits(
    worktree: &CloneWorktree,
    push: &ShownPush<'_>,
) -> Result<(), RunError> {
    let commits = list_unpushed_commits(
        worktree,
        push.newest_commit,
        &push.server_commits,
    )
    .await?;
    if commits != push.commits {
        return Err(RunError::OtherCommitsThanShown);
    }
    Ok(())
}

async fn log_push<S: RunnerServer, P: BranchPusher>(
    context: &RunContext<S, P>,
    step: &StepPlan,
    note: &str,
) -> Result<(), RunError> {
    let event = note_in_log(&step.name, note, Utc::now());
    let server = context.server.as_ref();
    post_run_events(server, context.run_id, vec![event]).await?;
    Ok(())
}

async fn report_denied_push<S: RunnerServer, P: BranchPusher>(
    context: &RunContext<S, P>,
    checkout: &RepositoryCheckout,
) -> Result<(), RunError> {
    let note = describe_denied_push(
        &context.workspace.branch,
        &checkout.repository.address,
    );
    let event = chat_appended(ChatAuthor::Tool, &note, Utc::now());
    let server = context.server.as_ref();
    post_run_events(server, context.run_id, vec![event]).await?;
    Ok(())
}
