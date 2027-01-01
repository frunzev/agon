use agon_shared::policies::ProtectedFiles;

use crate::tasks::features::run_task::{
    Departure, RunError, RunWorkspace, StepPlan,
    combine_change_commit_subjects, commit_uncommitted_changes,
    compose_change_commit_subject, remove_idle_task_folder,
};

pub async fn leave_worktree(workspace: &RunWorkspace) {
    let mut steps_in_folder = workspace.working_steps.lock().await;
    if steps_in_folder.leave() == Departure::LastOut {
        remove_idle_task_folder(workspace);
    }
}

pub async fn leave_worktree_with_changes(
    workspace: &RunWorkspace,
    step: &StepPlan,
    protected_files: &ProtectedFiles,
) -> Result<(Departure, Vec<String>), RunError> {
    let step_subject =
        compose_change_commit_subject(&step.name, step.choice.agent);
    let mut steps_in_folder = workspace.working_steps.lock().await;
    let departure = steps_in_folder.leave_with_changes(step_subject);
    if departure == Departure::OthersStillWorking {
        return Ok((departure, Vec::new()));
    }

    let step_subjects = steps_in_folder.take_uncommitted_step_subjects();
    let subject = combine_change_commit_subjects(&step_subjects);
    let left_out =
        commit_every_checkout(workspace, &subject, protected_files).await?;
    remove_idle_task_folder(workspace);
    Ok((departure, left_out))
}

async fn commit_every_checkout(
    workspace: &RunWorkspace,
    subject: &str,
    protected_files: &ProtectedFiles,
) -> Result<Vec<String>, RunError> {
    let mut left_out = Vec::new();
    for checkout in &workspace.checkouts {
        let committing = commit_uncommitted_changes(
            &checkout.worktree,
            subject,
            protected_files,
        );
        let files = committing.await.map_err(|source| {
            let repository = checkout.repository.address.clone();
            RunError::ChangesNotCommitted { repository, source }
        })?;
        let folder_name = checkout.folder_name();
        left_out
            .extend(files.iter().map(|file| format!("{folder_name}/{file}")));
    }
    Ok(left_out)
}
