use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use agon_modules::projects::CLONE_ADDRESS_FILE_NAME;
use agon_modules::tasks::{
    HeldWork, TaskFolder, WorktreeLifetime, WorktreePlan, create_worktrees,
    remove_forgotten_tasks,
};
use agon_shared::git::{CloneLocks, GIT_DIRECTORY_NAME, WorktreeError};
use proptest::prelude::*;

use crate::support::hub_files_and_terminal_properties::held_folders::{
    any_task_id, to_case_error,
};
use crate::support::text_and_worktree_properties::locked_folder::LockedFolder;
use crate::support::text_and_worktree_properties::worktree_folders::{
    CaseResult, GIT_CASES, PreparedTask, create_new_task, plan_new_task,
    prepare_folders,
};
use crate::support::worktree_support::{any_hostile_title, any_lifetime};

const FIRST_TASK: u128 = 0x9999_0000_0000_4000_8000_0000_0000_0009;
const SECOND_TASK: u128 = 0xaaaa_0000_0000_4000_8000_0000_0000_000a;
const LOCKED_FOLDER_NAME: &str = "locked";

fn create_task_without_clone(
    title: &str,
    lifetime: WorktreeLifetime,
) -> CaseResult<PreparedTask> {
    let task = create_new_task(FIRST_TASK, title, lifetime, 1)?;
    let cached_clone = &task.plan.repositories[0].cached_clone;
    fs::remove_dir_all(cached_clone).map_err(to_case_error)?;
    Ok(task)
}

fn refused_creation(plan: &WorktreePlan) -> CaseResult<WorktreeError> {
    let creation = create_worktrees(plan, &CloneLocks::default());
    creation
        .err()
        .ok_or_else(|| to_case_error("the worktrees were created"))
}

fn is_change_refused_at(problem: &WorktreeError, folder: &Path) -> bool {
    matches!(
        problem,
        WorktreeError::ChangeFolder { path, .. } if path == folder
    )
}

fn is_unresolved_at(problem: &WorktreeError, folder: &Path) -> bool {
    matches!(
        problem,
        WorktreeError::ResolveFolder { path, .. } if path == folder
    )
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(GIT_CASES))]

    #[test]
    fn test_ensure_not_blocked_property_a_root_that_is_a_file_is_reported(
        title in any_hostile_title(),
        lifetime in any_lifetime(),
    ) {
        let task = plan_new_task(FIRST_TASK, &title, lifetime, 1)?;
        fs::write(&task.folders.worktrees_root, "not a folder")
            .map_err(to_case_error)?;

        let problem = refused_creation(&task.plan)?;

        let task_folder = &task.plan.task_folder;
        prop_assert!(is_unresolved_at(&problem, task_folder), "{problem}");
    }

    #[test]
    fn test_create_worktrees_property_a_read_only_root_is_reported(
        title in any_hostile_title(),
        lifetime in any_lifetime(),
    ) {
        let task = plan_new_task(FIRST_TASK, &title, lifetime, 1)?;
        let _locked_root =
            LockedFolder::create(&task.folders.worktrees_root)?;

        let problem = refused_creation(&task.plan)?;

        let task_folder = &task.plan.task_folder;
        prop_assert!(is_change_refused_at(&problem, task_folder), "{problem}");
    }

    #[test]
    fn test_prepare_repository_worktree_property_needs_the_address_record(
        title in any_hostile_title(),
        lifetime in any_lifetime(),
    ) {
        let task = create_new_task(FIRST_TASK, &title, lifetime, 1)?;
        let sibling = task.plan_sibling(SECOND_TASK, &title, lifetime)?;
        let cached_clone = &sibling.repositories[0].cached_clone;
        let address_record = cached_clone.join(CLONE_ADDRESS_FILE_NAME);
        fs::remove_file(&address_record).map_err(to_case_error)?;
        fs::create_dir(&address_record).map_err(to_case_error)?;

        let problem = refused_creation(&sibling)?;

        let is_reported = is_change_refused_at(&problem, cached_clone);
        prop_assert!(is_reported, "{problem}");
        prop_assert!(!sibling.repositories[0].worktree.exists());
    }

    #[test]
    fn test_resolve_folder_property_a_reused_worktree_needs_its_clone(
        title in any_hostile_title(),
        lifetime in any_lifetime(),
    ) {
        let task = create_task_without_clone(&title, lifetime)?;

        let problem = refused_creation(&task.plan)?;

        let cached_clone = &task.plan.repositories[0].cached_clone;
        let git_directory = cached_clone.join(GIT_DIRECTORY_NAME);
        prop_assert!(is_unresolved_at(&problem, &git_directory), "{problem}");
    }

    #[test]
    fn test_remove_folder_property_a_folder_that_stays_is_reported(
        task_id in any_task_id(),
        folder_name in "[a-z]{1,10}",
    ) {
        let folders = prepare_folders()?;
        let folder = folders.worktrees_root.join(folder_name);
        let locked = LockedFolder::create(&folder.join(LOCKED_FOLDER_NAME))?;
        let held_work = HeldWork {
            task_folders: vec![TaskFolder {
                folder: folder.clone(),
                task_id,
            }],
            ..HeldWork::default()
        };

        let problems =
            remove_forgotten_tasks(&held_work, &BTreeSet::from([task_id]));

        let is_reported = problems
            .iter()
            .any(|problem| is_change_refused_at(problem, &folder));
        prop_assert!(is_reported);
        prop_assert!(locked.still_holds_its_file());
    }
}
