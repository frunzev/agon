use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::Path;

use orchestration_api::work::{RepositoryPatch, RunAssignment};
use orchestration_core::identifiers::DeviceId;
use orchestration_hub::worktrees::WorktreeOrigin;

use crate::assignment_prompt::find_run_step;
use crate::patch_text::read_patch_text;
use crate::run_workspace::RepositoryCheckout;
use crate::runner_log::log_unjoined_work;
use crate::saved_work_joining::join_saved_patch;
use crate::unfinished_work::{UnfinishedWorkError, name_file_beside_clone};
use crate::working_steps::WorkingSteps;

const SAVED_PATCH_NAME: &str = "agon-saved-work.patch";
const SAVED_WORK_HEADING: &str = "## Saved work";

pub(crate) struct KeptPatch {
    pub(crate) saved: RepositoryPatch,
    repository_folder: String,
    file_name: String,
}

pub(crate) fn find_assigned_runner(
    assignment: &RunAssignment,
) -> Option<DeviceId> {
    let step = find_run_step(&assignment.run, &assignment.step_name)?;
    step.runner.clone()
}

pub(crate) async fn take_unfinished_work(
    assignment: &RunAssignment,
    checkouts: &[RepositoryCheckout],
    steps_in_folder: &WorkingSteps,
) -> Result<Vec<KeptPatch>, UnfinishedWorkError> {
    let own_runner = find_assigned_runner(assignment);
    let mut kept_patches = Vec::new();
    for saved in &assignment.unfinished_work {
        let checkout = checkouts
            .iter()
            .find(|checkout| checkout.repository.address == saved.address)
            .ok_or_else(|| {
                UnfinishedWorkError::UnknownRepository(saved.address.clone())
            })?;
        let is_own_copy = own_runner.is_some() && saved.saved_by == own_runner;
        if is_own_copy && checkout.origin == WorktreeOrigin::Reused {
            continue;
        }

        let worktree = &checkout.worktree;
        let patch_file = name_file_beside_clone(worktree, SAVED_PATCH_NAME)?;
        fs::write(&patch_file, read_patch_text(&saved.patch)?)?;
        let joining = join_saved_patch(worktree, &patch_file, steps_in_folder);
        match joining.await {
            Ok(()) => fs::remove_file(&patch_file)?,
            Err(problem) => {
                log_unjoined_work(assignment.run.id, &problem);
                let kept = keep_beside_folder(saved, checkout, &patch_file)?;
                kept_patches.push(kept);
            }
        }
    }
    Ok(kept_patches)
}

fn keep_beside_folder(
    saved: &RepositoryPatch,
    checkout: &RepositoryCheckout,
    patch_file: &Path,
) -> Result<KeptPatch, UnfinishedWorkError> {
    let mut content_hasher = DefaultHasher::new();
    saved.patch.hash(&mut content_hasher);
    let content_mark = content_hasher.finish();
    let repository_folder = checkout.folder_name();
    let file_name =
        format!("{repository_folder}-saved-work-{content_mark:016x}.patch");
    let kept_file = checkout.worktree.folder.with_file_name(&file_name);
    fs::rename(patch_file, kept_file)?;
    Ok(KeptPatch {
        saved: saved.clone(),
        repository_folder,
        file_name,
    })
}

pub(crate) fn describe_kept_patch(kept: &KeptPatch) -> String {
    format!(
        "The saved work of this step could not be joined with {}/. It is \
         kept beside that folder in {}.",
        kept.repository_folder, kept.file_name
    )
}

pub(crate) fn compose_saved_work_section(kept: &KeptPatch) -> String {
    let note = describe_kept_patch(kept);
    format!(
        "{SAVED_WORK_HEADING}\n{note} Take over what {}/ lacks before you \
         do anything else, and leave the file where it is.",
        kept.repository_folder
    )
}
