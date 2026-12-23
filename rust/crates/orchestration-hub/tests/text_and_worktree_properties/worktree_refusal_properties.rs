use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use orchestration_hub::cached_clones::CLONE_ADDRESS_FILE_NAME;
use orchestration_hub::clone_locks::CloneLocks;
use orchestration_hub::held_work::{HeldWork, TaskFolder};
use orchestration_hub::leftover_removal::remove_forgotten_tasks;
use orchestration_hub::workspace_mounts::GIT_DIRECTORY_NAME;
use orchestration_hub::worktree_plan::{WorktreeLifetime, WorktreePlan};
use orchestration_hub::worktrees::{
    WorktreeError, create_worktrees, remove_worktrees,
};
use proptest::prelude::*;

use crate::hub_files_and_terminal_properties::held_folders::{
    any_task_id, to_case_error,
};
use crate::text_and_worktree_properties::locked_folder::LockedFolder;
use crate::text_and_worktree_properties::worktree_folders::{
    CaseResult, GIT_CASES, PreparedTask, create_new_task, plan_new_task,
    prepare_folders,
};
use crate::worktree_support::{any_hostile_title, any_lifetime};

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

fn refused_removal(plan: &WorktreePlan) -> CaseResult<WorktreeError> {
    let removal = remove_worktrees(plan, &CloneLocks::default());
    removal
        .err()
        .ok_or_else(|| to_case_error("the worktrees were removed"))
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
    fn test_remove_worktrees_property_work_stays_when_git_cannot_run(
        title in any_hostile_title(),
        lifetime in any_lifetime(),
    ) {
        let task = create_task_without_clone(&title, lifetime)?;

        let problem = refused_removal(&task.plan)?;

        let is_git_problem = matches!(problem, WorktreeError::StartGit(_));
        prop_assert!(is_git_problem, "{problem}");
        prop_assert!(task.first_worktree().is_dir());
    }

    #[test]
    fn test_remove_worktrees_property_a_folder_that_stays_is_reported(
        title in any_hostile_title(),
        lifetime in any_lifetime(),
    ) {
        let task = plan_new_task(FIRST_TASK, &title, lifetime, 1)?;
        let task_folder = &task.plan.task_folder;
        let locked =
            LockedFolder::create(&task_folder.join(LOCKED_FOLDER_NAME))?;

        let problem = refused_removal(&task.plan)?;

        prop_assert!(is_change_refused_at(&problem, task_folder), "{problem}");
        prop_assert!(locked.still_holds_its_file());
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
            task_branches: Vec::new(),
        };

        let removal =
            remove_forgotten_tasks(&held_work, &BTreeSet::from([task_id]));

        let is_reported = removal
            .is_err_and(|problem| is_change_refused_at(&problem, &folder));
        prop_assert!(is_reported);
        prop_assert!(locked.still_holds_its_file());
    }
}
