use std::fs;

use orchestration_hub::workspace_mounts::GIT_DIRECTORY_NAME;
use orchestration_hub::worktree_plan::WorktreeLifetime;
use orchestration_hub::worktrees::WorktreeOrigin;
use proptest::prelude::*;

use crate::hub_files_and_terminal_properties::held_folders::to_case_error;
use crate::text_and_worktree_properties::worktree_folders::{
    GIT_CASES, REPOSITORY_NAMES, create, plan_new_task,
};
use crate::worktree_support::{any_hostile_title, any_lifetime};

const FIRST_TASK: u128 = 0x1111_0000_0000_4000_8000_0000_0000_0001;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(GIT_CASES))]

    #[test]
    fn test_create_worktrees_property_mounts_hold_the_real_folders(
        title in any_hostile_title(),
        repository_count in 1..=REPOSITORY_NAMES.len(),
    ) {
        let task = plan_new_task(
            FIRST_TASK,
            &title,
            WorktreeLifetime::PerTask,
            repository_count,
        )?;
        let plan = &task.plan;

        let prepared = create(plan)?;

        let real_task_folder =
            plan.task_folder.canonicalize().map_err(to_case_error)?;
        prop_assert_eq!(&prepared.mounts.task_folder, &real_task_folder);
        prop_assert!(prepared.mounts.placeholder_mounts.is_empty());
        let mut expected_git_directories = Vec::new();
        for repository in &plan.repositories {
            let git_directory =
                repository.cached_clone.join(GIT_DIRECTORY_NAME);
            expected_git_directories
                .push(git_directory.canonicalize().map_err(to_case_error)?);
        }
        prop_assert_eq!(
            &prepared.mounts.git_directories,
            &expected_git_directories
        );
        let prepared_paths: Vec<_> = prepared
            .worktrees
            .iter()
            .map(|worktree| worktree.path.clone())
            .collect();
        let planned_paths: Vec<_> = plan
            .repositories
            .iter()
            .map(|planned| planned.worktree.clone())
            .collect();
        prop_assert_eq!(prepared_paths, planned_paths);
    }

    #[test]
    fn test_prepare_repository_worktree_property_empty_leftover_is_filled(
        title in any_hostile_title(),
        lifetime in any_lifetime(),
    ) {
        let task = plan_new_task(FIRST_TASK, &title, lifetime, 1)?;
        let plan = &task.plan;
        let worktree = &plan.repositories[0].worktree;
        fs::create_dir_all(worktree).map_err(to_case_error)?;

        let prepared = create(plan)?;

        prop_assert_eq!(prepared.worktrees[0].origin, WorktreeOrigin::Created);
        prop_assert!(worktree.join("README.md").is_file());
    }
}
