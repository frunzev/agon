use std::convert::Infallible;

use orchestration_api::work::{RepositoryPatch, RunEvent};
use orchestration_hub::worktrees::WorktreeOrigin;

use crate::branch_pusher::BranchPusher;
use crate::run_context::RunContext;
use crate::run_events::post_run_events;
use crate::run_workspace::RepositoryCheckout;
use crate::runner_log::log_unfinished_work_failure;
use crate::runner_server::RunnerServer;
use crate::steady_interval::steady_interval;
use crate::unfinished_work::{
    UnfinishedWorkError, apply_repository_patch, read_repository_patch,
};

async fn read_unfinished_work(
    checkouts: &[RepositoryCheckout],
) -> Result<Vec<RepositoryPatch>, UnfinishedWorkError> {
    let mut changes = Vec::new();
    for checkout in checkouts {
        let patch = read_repository_patch(&checkout.worktree).await?;
        if !patch.is_empty() {
            changes.push(RepositoryPatch {
                address: checkout.repository.address.clone(),
                patch,
            });
        }
    }
    Ok(changes)
}

pub(crate) async fn apply_unfinished_work(
    checkouts: &[RepositoryCheckout],
    changes: &[RepositoryPatch],
) -> Result<(), UnfinishedWorkError> {
    for change in changes {
        let checkout = checkouts
            .iter()
            .find(|checkout| checkout.repository.address == change.address)
            .ok_or_else(|| {
                UnfinishedWorkError::UnknownRepository(change.address.clone())
            })?;
        if checkout.origin == WorktreeOrigin::Created {
            apply_repository_patch(&checkout.worktree, &change.patch).await?;
        }
    }
    Ok(())
}

async fn save_changed_work<S: RunnerServer, P: BranchPusher>(
    context: &RunContext<S, P>,
    step_name: &str,
    last_saved: Vec<RepositoryPatch>,
) -> Vec<RepositoryPatch> {
    let run_id = context.run_id;
    let current =
        match read_unfinished_work(&context.workspace.checkouts).await {
            Ok(current) => current,
            Err(problem) => {
                log_unfinished_work_failure(run_id, &problem);
                return last_saved;
            }
        };
    if current == last_saved {
        return last_saved;
    }

    let saved = RunEvent::UnfinishedWorkSaved {
        step_name: step_name.to_owned(),
        changes: current.clone(),
    };
    let server = context.server.as_ref();
    match post_run_events(server, run_id, vec![saved]).await {
        Ok(()) => current,
        Err(problem) => {
            log_unfinished_work_failure(run_id, &problem);
            last_saved
        }
    }
}

pub(crate) async fn keep_saving_unfinished_work<
    S: RunnerServer,
    P: BranchPusher,
>(
    context: &RunContext<S, P>,
    step_name: &str,
) -> Infallible {
    let mut timer = steady_interval(context.unfinished_work_save_interval);
    let mut last_saved = context.saved_unfinished_work.clone();
    loop {
        timer.tick().await;
        last_saved = save_changed_work(context, step_name, last_saved).await;
    }
}
