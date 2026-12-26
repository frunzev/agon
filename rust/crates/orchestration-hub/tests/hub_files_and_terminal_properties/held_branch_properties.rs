use std::fs;
use std::slice::from_ref;

use orchestration_core::identifiers::TaskId;
use orchestration_hub::held_work::list_held_work;
use proptest::prelude::*;

use crate::hub_files_and_terminal_properties::held_folders::{
    TASK_BRANCH_PREFIX, any_address, any_slug, any_task_id,
    create_cached_clone, create_held_folders, task_folder_name, to_case_error,
};

const GIT_CASES: u32 = 6;

fn task_branch_name(slug: &str, task_id: TaskId) -> String {
    format!("{TASK_BRANCH_PREFIX}{}", task_folder_name(slug, task_id))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(GIT_CASES))]

    #[test]
    fn test_list_task_branches_property_run_branches_name_their_task(
        address in any_address(),
        slug in any_slug(),
        task_id in any_task_id(),
        run_number in 1_u32..100,
    ) {
        let folders = create_held_folders().map_err(to_case_error)?;
        let base_branch = task_branch_name(&slug, task_id);
        let branch = format!("{base_branch}-run-{run_number}");
        let cache_root = &folders.roots.cache_root;
        create_cached_clone(cache_root, &address, from_ref(&branch))
            .map_err(to_case_error)?;

        let held_work = list_held_work(&folders.roots).map_err(to_case_error)?;

        let branches: Vec<(String, TaskId)> = held_work
            .task_branches
            .into_iter()
            .map(|task_branch| (task_branch.branch, task_branch.task_id))
            .collect();
        prop_assert_eq!(branches, vec![(branch, task_id)]);
    }

    #[test]
    fn test_list_real_clones_property_folders_without_git_are_skipped(
        address in any_address(),
        task_id in any_task_id(),
    ) {
        let folders = create_held_folders().map_err(to_case_error)?;
        let branch = task_branch_name("work", task_id);
        let clone =
            create_cached_clone(&folders.roots.cache_root, &address, &[branch])
                .map_err(to_case_error)?;
        fs::remove_dir_all(clone.join(".git")).map_err(to_case_error)?;

        let held_work = list_held_work(&folders.roots).map_err(to_case_error)?;

        prop_assert_eq!(held_work.task_branches, Vec::new());
    }

    #[test]
    fn test_list_real_clones_property_odd_folder_names_are_skipped(
        folder_name in "[A-Z][A-Z0-9]{0,8}",
        task_id in any_task_id(),
    ) {
        let folders = create_held_folders().map_err(to_case_error)?;
        let cache_root = &folders.roots.cache_root;
        let branch = task_branch_name("work", task_id);
        let clone = create_cached_clone(cache_root, "a.test/b/c", &[branch])
            .map_err(to_case_error)?;
        let renamed = cache_root.join(folder_name);
        fs::rename(&clone, &renamed).map_err(to_case_error)?;

        let held_work = list_held_work(&folders.roots).map_err(to_case_error)?;

        prop_assert_eq!(held_work.task_branches, Vec::new());
    }
}
