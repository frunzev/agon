use std::fs;
use std::path::{Path, PathBuf};
use std::slice::from_ref;

use orchestration_core::identifiers::TaskId;
use orchestration_hub::held_work::list_held_work;
use orchestration_hub::leftover_removal::{
    remove_forgotten_tasks, remove_unused_clones,
};
use orchestration_hub::worktrees::WorktreeError;
use proptest::collection::vec;
use proptest::prelude::*;
use uuid::Uuid;

use crate::forged_records::forge_worktree_record;
use crate::hub_files_and_terminal_properties::held_folders::{
    HeldFolders, TASK_BRANCH_PREFIX, create_cached_clone, create_held_folders,
    task_folder_name, to_case_error,
};
use crate::planted_programs::plant_link;
use crate::text_and_worktree_properties::locked_folder::LockedFolder;
use crate::text_and_worktree_properties::worktree_folders::{
    CaseResult, GIT_CASES, branch_exists,
};

const MOST_CLONES: usize = 4;
const PLANTED_LINK_NAME: &str = "planted-link";

struct HeldClone {
    address: String,
    folder: PathBuf,
    branch: String,
    is_refused: bool,
}

fn name_task_folder(position: usize) -> CaseResult<String> {
    let number = u128::try_from(position).map_err(to_case_error)?;
    let task_id = TaskId(Uuid::from_u128(number));
    Ok(task_folder_name("work", task_id))
}

fn name_task_branch(position: usize) -> CaseResult<String> {
    let folder_name = name_task_folder(position)?;
    Ok(format!("{TASK_BRANCH_PREFIX}{folder_name}"))
}

fn create_clones(
    folders: &HeldFolders,
    refusals: &[bool],
) -> CaseResult<Vec<HeldClone>> {
    let cache_root = &folders.roots.cache_root;
    let mut clones = Vec::new();
    for (position, is_refused) in refusals.iter().enumerate() {
        let address = format!("local.test/acme/app-{position}");
        let branch = name_task_branch(position)?;
        let folder =
            create_cached_clone(cache_root, &address, from_ref(&branch))
                .map_err(to_case_error)?;
        clones.push(HeldClone {
            address,
            folder,
            branch,
            is_refused: *is_refused,
        });
    }
    Ok(clones)
}

fn lead_refused_clones_outside(
    folders: &HeldFolders,
    clones: &[HeldClone],
) -> CaseResult<()> {
    let outside = folders.temporary.path();
    for clone in clones {
        let link = clone.folder.join(".git").join(PLANTED_LINK_NAME);
        if clone.is_refused {
            plant_link(&link, outside).map_err(to_case_error)?;
        }
    }
    Ok(())
}

fn create_partly_refused_clones(
    refusals: &[bool],
) -> CaseResult<(HeldFolders, Vec<HeldClone>)> {
    let folders = create_held_folders().map_err(to_case_error)?;
    let clones = create_clones(&folders, refusals)?;
    lead_refused_clones_outside(&folders, &clones)?;
    Ok((folders, clones))
}

fn names_folder(problems: &[WorktreeError], folder: &Path) -> bool {
    let folder_text = folder.display().to_string();
    problems
        .iter()
        .any(|problem| problem.to_string().contains(&folder_text))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(GIT_CASES))]

    #[test]
    fn test_list_held_work_property_a_refused_clone_hides_no_other(
        refusals in vec(any::<bool>(), 1..MOST_CLONES),
    ) {
        let (folders, clones) = create_partly_refused_clones(&refusals)?;

        let held_work = list_held_work(&folders.roots).map_err(to_case_error)?;

        for clone in &clones {
            let is_listed = held_work
                .task_branches
                .iter()
                .any(|held| held.branch == clone.branch);
            let is_reported =
                held_work.unreadable_clones.iter().any(|unreadable| {
                    unreadable.cached_clone == clone.folder
                        && unreadable.reason.contains(PLANTED_LINK_NAME)
                });
            prop_assert_eq!(is_listed, !clone.is_refused);
            prop_assert_eq!(is_reported, clone.is_refused);
        }
    }

    #[test]
    fn test_remove_forgotten_tasks_property_a_refused_clone_stops_no_other(
        refusals in vec(any::<bool>(), 1..MOST_CLONES),
    ) {
        let folders = create_held_folders().map_err(to_case_error)?;
        let clones = create_clones(&folders, &refusals)?;
        let held_work = list_held_work(&folders.roots).map_err(to_case_error)?;
        lead_refused_clones_outside(&folders, &clones)?;

        let problems =
            remove_forgotten_tasks(&held_work, &held_work.list_task_ids());

        for clone in &clones {
            let has_branch = branch_exists(&clone.folder, &clone.branch)?;
            prop_assert_eq!(has_branch, clone.is_refused);
            let is_reported = names_folder(&problems, &clone.folder);
            prop_assert_eq!(is_reported, clone.is_refused);
        }
    }

    #[test]
    fn test_remove_forgotten_tasks_property_a_claimed_branch_is_deleted_too(
        claims in vec(any::<bool>(), 1..MOST_CLONES),
    ) {
        let folders = create_held_folders().map_err(to_case_error)?;
        let mut branches = Vec::new();
        for position in 0..claims.len() {
            branches.push(name_task_branch(position)?);
        }
        let cache_root = &folders.roots.cache_root;
        let clone =
            create_cached_clone(cache_root, "local.test/acme/app", &branches)
                .map_err(to_case_error)?;
        for (position, branch) in branches.iter().enumerate() {
            let record_name = format!("claim-{position}");
            let claimant = folders.temporary.path().join(&record_name);
            if claims[position] {
                fs::create_dir_all(claimant.join(".git"))?;
                let git_folder = clone.join(".git");
                forge_worktree_record(
                    &git_folder,
                    &record_name,
                    &claimant,
                    branch,
                )?;
            }
        }
        let held_work = list_held_work(&folders.roots).map_err(to_case_error)?;

        let problems =
            remove_forgotten_tasks(&held_work, &held_work.list_task_ids());

        prop_assert!(problems.is_empty(), "{problems:?}");
        for branch in &branches {
            prop_assert!(!branch_exists(&clone, branch)?);
        }
    }

    #[test]
    fn test_remove_forgotten_tasks_property_a_locked_folder_stops_no_other(
        locks in vec(any::<bool>(), 1..MOST_CLONES),
    ) {
        let folders = create_held_folders().map_err(to_case_error)?;
        let mut task_folders = Vec::new();
        let mut locked_folders = Vec::new();
        for (position, is_locked) in locks.iter().enumerate() {
            let folder_name = name_task_folder(position)?;
            let folder = folders.roots.worktrees_root.join(folder_name);
            fs::create_dir_all(&folder)?;
            if *is_locked {
                let locked = folder.join("locked");
                locked_folders.push(LockedFolder::create(&locked)?);
            }
            task_folders.push(folder);
        }
        let held_work = list_held_work(&folders.roots).map_err(to_case_error)?;

        let problems =
            remove_forgotten_tasks(&held_work, &held_work.list_task_ids());

        for (folder, is_locked) in task_folders.iter().zip(&locks) {
            prop_assert_eq!(folder.exists(), *is_locked);
            prop_assert_eq!(names_folder(&problems, folder), *is_locked);
        }
    }

    #[test]
    fn test_remove_unused_clones_property_a_refused_clone_stops_no_other(
        refusals in vec(any::<bool>(), 1..MOST_CLONES),
    ) {
        let (folders, clones) = create_partly_refused_clones(&refusals)?;
        let mut addresses = Vec::new();
        for clone in &clones {
            addresses.push(clone.address.clone());
        }

        let held_work = list_held_work(&folders.roots).map_err(to_case_error)?;
        let deleted_tasks = held_work.list_task_ids();

        let mut problems = remove_forgotten_tasks(&held_work, &deleted_tasks);
        problems.extend(remove_unused_clones(&folders.roots, &addresses));

        for clone in &clones {
            prop_assert_eq!(clone.folder.exists(), clone.is_refused);
            let is_reported = names_folder(&problems, &clone.folder);
            prop_assert_eq!(is_reported, clone.is_refused);
        }
    }
}
