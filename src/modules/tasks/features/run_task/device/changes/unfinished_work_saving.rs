use std::convert::Infallible;

use chrono::Utc;
use thiserror::Error;

use super::unfinished_work::{UnfinishedWorkError, read_repository_patch};
use crate::projects::{BranchPusher, note_in_log, shorten_reason};
use crate::tasks::features::run_task::{
    RunContext, RunWorkspace, RunnerServer, SandboxCopyError, ServerError,
    log_unfinished_work_failure, send_run_events, steady_interval,
};
use crate::tasks::shared::{RepositoryPatch, RunEvent};

const FAILED_SAVES_BEFORE_NOTE: usize = 2;
const UNSAVED_NOTE: &str = "The newest changes of this step could not be \
    saved, so another computer would go on without them";
const SAVED_AGAIN_NOTE: &str = "The changes of this step are saved again";

#[derive(Debug, Error)]
enum SavingProblem {
    #[error(transparent)]
    Reading(#[from] UnfinishedWorkError),
    #[error(transparent)]
    Posting(#[from] ServerError),
    #[error(transparent)]
    BringingBack(#[from] SandboxCopyError),
}

struct WorkSaves {
    last_saved: Vec<RepositoryPatch>,
    failed_in_a_row: usize,
}

async fn read_unfinished_work(
    workspace: &RunWorkspace,
) -> Result<Vec<RepositoryPatch>, UnfinishedWorkError> {
    let _one_save_at_a_time = workspace.working_steps.lock().await;
    let mut changes = Vec::new();
    for checkout in &workspace.checkouts {
        let repository = &checkout.repository;
        let patch = read_repository_patch(
            &checkout.worktree,
            &workspace.branch,
            &repository.default_branch,
        )
        .await?;
        if !patch.is_empty() {
            changes.push(RepositoryPatch {
                address: repository.address.clone(),
                patch,
                saved_by: workspace.runner.clone(),
            });
        }
    }
    for kept in &workspace.kept_patches {
        changes.push(kept.saved.clone());
    }
    Ok(changes)
}

async fn save_changed_work<S: RunnerServer, P: BranchPusher>(
    context: &RunContext<S, P>,
    step_name: &str,
    last_saved: &[RepositoryPatch],
) -> Result<Vec<RepositoryPatch>, SavingProblem> {
    if let Some(project) = &context.sandbox_project {
        project.bring_back().await?;
    }
    let current = read_unfinished_work(&context.workspace).await?;
    if current != last_saved {
        let saved = RunEvent::UnfinishedWorkSaved {
            step_name: step_name.to_owned(),
            changes: current.clone(),
        };
        let server = context.server.as_ref();
        send_run_events(server, context.run_id, vec![saved]).await?;
    }
    Ok(current)
}

async fn tell_in_log<S: RunnerServer, P: BranchPusher>(
    context: &RunContext<S, P>,
    step_name: &str,
    note: &str,
) -> Result<(), ServerError> {
    let told = note_in_log(step_name, note, Utc::now());
    let server = context.server.as_ref();
    send_run_events(server, context.run_id, vec![told]).await
}

async fn save_and_tell<S: RunnerServer, P: BranchPusher>(
    context: &RunContext<S, P>,
    step_name: &str,
    saves: &mut WorkSaves,
) -> Result<(), SavingProblem> {
    let saving =
        save_changed_work(context, step_name, &saves.last_saved).await;
    match saving {
        Ok(saved_patches) => {
            let was_told = saves.failed_in_a_row >= FAILED_SAVES_BEFORE_NOTE;
            saves.last_saved = saved_patches;
            saves.failed_in_a_row = 0;
            if was_told {
                tell_in_log(context, step_name, SAVED_AGAIN_NOTE).await?;
            }
            Ok(())
        }
        Err(problem) => {
            saves.failed_in_a_row += 1;
            if saves.failed_in_a_row == FAILED_SAVES_BEFORE_NOTE {
                let reason = shorten_reason(&problem);
                let note = format!("{UNSAVED_NOTE}: {reason}");
                tell_in_log(context, step_name, &note).await?;
            }
            Err(problem)
        }
    }
}

pub async fn keep_saving_unfinished_work<S: RunnerServer, P: BranchPusher>(
    context: &RunContext<S, P>,
    step_name: &str,
) -> Infallible {
    let mut timer = steady_interval(context.unfinished_work_save_interval);
    let mut saves = WorkSaves {
        last_saved: context.saved_unfinished_work.clone(),
        failed_in_a_row: 0,
    };
    loop {
        timer.tick().await;
        let saving = save_and_tell(context, step_name, &mut saves).await;
        if let Err(problem) = saving {
            log_unfinished_work_failure(context.run_id, &problem);
        }
    }
}
