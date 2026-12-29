use std::fs;
use std::path::PathBuf;

use orchestration_core::agent_place::AgentPlace;
use orchestration_core::identifiers::TaskId;
use orchestration_hub::held_work::list_held_work;
use orchestration_hub::leftover_removal::remove_task_folder;
use orchestration_hub::task_places::{note_task_place, read_task_place};
use orchestration_hub::worktrees::WorktreeError;
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::select;

use crate::hub_files_and_terminal_properties::held_folders::{
    HeldFolders, any_slug, any_task_id, create_held_folders,
    create_task_folder, task_folder_name, to_case_error,
};

const MOST_STEPS: usize = 4;
const NOTE_ENDINGS: [&str; 2] = [".in-a-container", ".on-this-computer"];

fn any_places() -> impl Strategy<Value = Vec<AgentPlace>> {
    let any_place =
        select(vec![AgentPlace::LocalProcess, AgentPlace::Container]);
    vec(any_place, 0..=MOST_STEPS)
}

fn hold_one_task(
    slug: &str,
    task_id: TaskId,
) -> Result<(HeldFolders, PathBuf), TestCaseError> {
    let folders = create_held_folders().map_err(to_case_error)?;
    let task_folder = create_task_folder(
        &folders.roots.worktrees_root,
        &task_folder_name(slug, task_id),
    )
    .map_err(to_case_error)?;
    Ok((folders, task_folder))
}

proptest! {
    #[test]
    fn test_read_task_place_property_work_in_a_container_is_never_forgotten(
        slug in any_slug(),
        task_id in any_task_id(),
        places in any_places(),
    ) {
        let (folders, folder) = hold_one_task(&slug, task_id)?;

        for place in &places {
            note_task_place(&folder, *place)?;
        }

        let expected = if places.contains(&AgentPlace::Container) {
            Some(AgentPlace::Container)
        } else {
            places.first().copied()
        };
        prop_assert_eq!(read_task_place(&folder)?, expected);
        let held_work = list_held_work(&folders.roots).map_err(to_case_error)?;
        prop_assert_eq!(held_work.task_folders.len(), 1);
    }

    #[test]
    fn test_remove_task_folder_property_its_notes_go_and_no_others(
        slug in any_slug(),
        removed_task in any_task_id(),
        kept_task in any_task_id(),
        places in any_places(),
    ) {
        prop_assume!(removed_task != kept_task);
        let folders = create_held_folders().map_err(to_case_error)?;
        let worktrees_root = &folders.roots.worktrees_root;
        fs::create_dir_all(worktrees_root)?;
        let removed =
            worktrees_root.join(task_folder_name(&slug, removed_task));
        let kept = worktrees_root.join(task_folder_name(&slug, kept_task));
        for place in &places {
            note_task_place(&removed, *place)?;
        }
        note_task_place(&kept, AgentPlace::Container)?;

        remove_task_folder(&removed).map_err(to_case_error)?;

        let kept_place = read_task_place(&kept)?;
        prop_assert_eq!(kept_place, Some(AgentPlace::Container));
        prop_assert_eq!(fs::read_dir(worktrees_root)?.count(), 1);
    }

    #[test]
    fn test_forget_task_place_property_a_note_that_stays_is_told(
        slug in any_slug(),
        task_id in any_task_id(),
        note_ending in select(NOTE_ENDINGS.to_vec()),
    ) {
        let (folders, folder) = hold_one_task(&slug, task_id)?;
        let folder_name = task_folder_name(&slug, task_id);
        let note_name = format!("{folder_name}{note_ending}");
        let note = folders.roots.worktrees_root.join(note_name);
        fs::create_dir(&note)?;

        let removal = remove_task_folder(&folder);

        let is_told = matches!(
            &removal,
            Err(WorktreeError::ChangeFolder { path, .. }) if *path == folder
        );
        prop_assert!(is_told, "{removal:?}");
        prop_assert!(!folder.exists());
        prop_assert!(note.is_dir());
    }
}
