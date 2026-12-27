use std::collections::BTreeSet;
use std::fs;

use orchestration_hub::held_work::list_held_work;
use orchestration_hub::leftover_removal::remove_unused_clones;
use orchestration_hub::worktree_plan::{WorktreeLifetime, WorktreePlan};
use proptest::prelude::*;

use crate::git_support::RunnerFolders;
use crate::hub_files_and_terminal_properties::held_folders::{
    TASK_BRANCH_PREFIX, any_address, any_slug, any_task_id,
    create_cached_clone, create_held_folders, task_folder_name, to_case_error,
};
use crate::text_and_worktree_properties::worktree_folders::{
    CaseResult, GIT_CASES, branch_exists, create, create_origins, forget_task,
    plan_task, prepare_folders, roots_of,
};
use crate::worktree_support::any_hostile_title;

const FIRST_TASK: u128 = 0x9999_0000_0000_4000_8000_0000_0000_0009;
const SECOND_TASK: u128 = 0xaaaa_0000_0000_4000_8000_0000_0000_000a;

fn two_tasks(
    title: &str,
) -> CaseResult<(RunnerFolders, WorktreePlan, WorktreePlan)> {
    let folders = prepare_folders()?;
    let origins = create_origins(&folders, 1)?;
    let lifetime = WorktreeLifetime::PerTask;
    let first = plan_task(&folders, FIRST_TASK, title, lifetime, &origins)?;
    let second = plan_task(&folders, SECOND_TASK, title, lifetime, &origins)?;
    create(&first)?;
    create(&second)?;
    Ok((folders, first, second))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(GIT_CASES))]

    #[test]
    fn test_list_task_branches_command_property_every_clone_is_asked(
        addresses in proptest::collection::btree_set(any_address(), 1..4),
        task_id in any_task_id(),
        slug in any_slug(),
    ) {
        let folders = create_held_folders().map_err(to_case_error)?;
        let task_branch = format!(
            "{TASK_BRANCH_PREFIX}{}",
            task_folder_name(&slug, task_id)
        );
        let mut clones = BTreeSet::new();
        for address in &addresses {
            let clone = create_cached_clone(
                &folders.roots.cache_root,
                address,
                std::slice::from_ref(&task_branch),
            )
            .map_err(to_case_error)?;
            clones.insert(clone);
        }

        let held_work =
            list_held_work(&folders.roots).map_err(to_case_error)?;

        let listed_clones: BTreeSet<_> = held_work
            .task_branches
            .iter()
            .map(|listed_branch| listed_branch.cached_clone.clone())
            .collect();
        prop_assert_eq!(listed_clones, clones);
        prop_assert_eq!(held_work.task_branches.len(), addresses.len());
    }

    #[test]
    fn test_list_worktrees_command_property_used_clones_are_untouched(
        title in any_hostile_title(),
        other_address in any_address(),
    ) {
        let (folders, first, second) = two_tasks(&title)?;

        let problems =
            remove_unused_clones(&roots_of(&folders), &[other_address]);

        prop_assert!(problems.is_empty(), "{problems:?}");
        prop_assert!(first.repositories[0].cached_clone.exists());
        prop_assert!(
            first.repositories[0].worktree.join("README.md").is_file()
        );
        prop_assert!(
            second.repositories[0].worktree.join("README.md").is_file()
        );
    }

    #[test]
    fn test_prune_worktrees_command_property_a_lost_folder_still_frees_branch(
        title in any_hostile_title(),
    ) {
        let (folders, first, _second) = two_tasks(&title)?;
        fs::remove_dir_all(&first.task_folder).map_err(to_case_error)?;

        forget_task(&folders, FIRST_TASK)?;

        prop_assert!(!branch_exists(
            &first.repositories[0].cached_clone,
            &first.branch
        )?);
    }
}
