use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::Path;

use agon_shared::git::run_git;
use agon_shared::ids::DeviceId;

use super::patch_text::read_patch_text;
use super::saved_work_joining::join_saved_patch;
use super::unfinished_work::{UnfinishedWorkError, name_file_beside_clone};
use crate::projects::HiddenFiles;
use crate::tasks::features::run_task::{
    RepositoryCheckout, WorkingSteps, WorktreeOrigin, find_run_step,
    log_unjoined_work,
};
use crate::tasks::shared::{RepositoryPatch, RunAssignment};

const SAVED_PATCH_NAME: &str = "agon-saved-work.patch";
const PATCH_LISTING: [&str; 3] = ["apply", "--numstat", "-z"];
const CHANGE_FIELDS: usize = 3;
const DAMAGED: &str = "it is damaged";
const RECORD_SEPARATOR: char = '\0';
const SAVED_WORK_HEADING: &str = "## Saved work";

#[derive(Debug)]
pub struct KeptPatch {
    pub(crate) saved: RepositoryPatch,
    repository_folder: String,
    file_name: String,
    withheld_because: Option<String>,
}

pub fn find_assigned_runner(assignment: &RunAssignment) -> Option<DeviceId> {
    let step = find_run_step(&assignment.run, &assignment.step_name)?;
    step.runner.clone()
}

pub async fn take_unfinished_work(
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
                let withheld_because =
                    find_secret(assignment, checkout, &patch_file).await;
                let kept_file =
                    keep_beside_folder(saved, checkout, &patch_file)?;
                let kept = KeptPatch {
                    withheld_because,
                    ..kept_file
                };
                kept_patches.push(kept);
            }
        }
    }
    Ok(kept_patches)
}

async fn find_secret(
    assignment: &RunAssignment,
    checkout: &RepositoryCheckout,
    patch_file: &Path,
) -> Option<String> {
    let hidden_files = HiddenFiles::of_clone(
        &checkout.folder_name(),
        assignment.protected_files.clone(),
    );
    let patch_file = patch_file.display().to_string();
    let listing = [&PATCH_LISTING[..], &[&patch_file]].concat();
    let Ok(listed) = run_git(&checkout.worktree, &listing).await else {
        return Some(DAMAGED.to_owned());
    };
    let mut names = listed
        .split_terminator(RECORD_SEPARATOR)
        .filter_map(|record| record.splitn(CHANGE_FIELDS, '\t').last());
    let secret = names.find(|name| hidden_files.hides(name))?;
    Some(format!(
        "it holds {secret}, which is on the list of files agents can't read"
    ))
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
        withheld_because: None,
    })
}

impl KeptPatch {
    pub(crate) fn file_name(&self) -> &str {
        &self.file_name
    }

    pub(crate) fn read_contents(
        &self,
    ) -> Result<Vec<u8>, UnfinishedWorkError> {
        Ok(read_patch_text(&self.saved.patch)?)
    }

    pub(crate) fn may_be_read_by_agents(&self) -> bool {
        self.withheld_because.is_none()
    }
}

pub fn describe_kept_patch(kept: &KeptPatch) -> String {
    let note = format!(
        "The saved work of this step could not be joined with {}/. It is \
         kept beside that folder in {}.",
        kept.repository_folder, kept.file_name
    );
    match &kept.withheld_because {
        Some(reason) => format!("{note} No agent gets it, because {reason}."),
        None => note,
    }
}

pub fn compose_saved_work_section(kept: &KeptPatch) -> String {
    let note = describe_kept_patch(kept);
    format!(
        "{SAVED_WORK_HEADING}\n{note} Take over what {}/ lacks before you \
         do anything else, and leave the file where it is.",
        kept.repository_folder
    )
}
