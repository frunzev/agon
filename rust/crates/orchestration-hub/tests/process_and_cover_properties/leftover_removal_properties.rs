use std::collections::BTreeSet;
use std::fs;
use std::os::unix::fs::symlink;

use orchestration_core::identifiers::TaskId;
use orchestration_hub::held_work::list_held_work;
use orchestration_hub::leftover_removal::{
    remove_forgotten_tasks, remove_unused_clones,
};
use proptest::prelude::*;

use crate::git_support::numbered_task_id;
use crate::process_and_cover_properties::leftover_support::{
    UNCOMMITTED_FILE, add_detached_worktree, create_leftovers, first_clone_of,
    forget_tasks_and_first_clone, list_addresses,
};
use crate::process_and_cover_properties::target_folders::fail_with;

const REMOVAL_CASES: u32 = 3;
const UNKNOWN_TASK_NUMBER: u128 = 0x9900;
const OUTSIDE_FOLDER_NAME: &str = "outside-worktrees";
const PRECIOUS_FILE: &str = "precious.txt";

fn any_unusual_name() -> impl Strategy<Value = String> {
    "[a-z][a-zA-Z0-9é中 _.-]{0,10}"
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(REMOVAL_CASES))]

    #[test]
    fn test_remove_forgotten_tasks_property_unknown_tasks_change_nothing(
        task_count in 1_usize..3,
        unknown_count in 1_u128..4,
    ) {
        let leftovers = create_leftovers(task_count)?;
        let roots = &leftovers.roots;
        let held_before = list_held_work(roots)
            .map_err(|problem| fail_with(&problem))?;
        let mut unknown_tasks: BTreeSet<TaskId> = BTreeSet::new();
        for offset in 0..unknown_count {
            let task_id = numbered_task_id(UNKNOWN_TASK_NUMBER + offset)
                .map_err(|problem| fail_with(&problem))?;
            unknown_tasks.insert(task_id);
        }

        let problems = remove_forgotten_tasks(&held_before, &unknown_tasks);

        prop_assert!(problems.is_empty(), "{problems:?}");
        let held_after = list_held_work(roots)
            .map_err(|problem| fail_with(&problem))?;
        prop_assert_eq!(held_after, held_before);
    }

    #[test]
    fn test_remove_unused_clones_property_used_addresses_keep_everything(
        task_count in 1_usize..3,
        unknown_addresses in proptest::collection::vec("[a-z./]{0,20}", 0..3),
    ) {
        let leftovers = create_leftovers(task_count)?;
        let planned_tasks = &leftovers.planned_tasks;
        let roots = &leftovers.roots;
        let addresses_before = list_addresses(&roots.cache_root)?;
        let mut unused = unknown_addresses;
        for address in &addresses_before {
            unused.push(address.to_uppercase());
        }

        let problems = remove_unused_clones(roots, &unused);

        prop_assert!(problems.is_empty(), "{problems:?}");
        prop_assert_eq!(list_addresses(&roots.cache_root)?, addresses_before);
        for planned in planned_tasks {
            for repository in &planned.plan.repositories {
                let note = repository.worktree.join(UNCOMMITTED_FILE);
                prop_assert!(note.exists());
            }
        }
    }

    #[test]
    fn test_list_linked_worktrees_property_finds_unusual_folder_names(
        names in proptest::collection::btree_set(any_unusual_name(), 1..3),
    ) {
        let leftovers = create_leftovers(1)?;
        let planned_tasks = &leftovers.planned_tasks;
        let roots = &leftovers.roots;
        let clone = first_clone_of(planned_tasks)?;
        let mut added = Vec::new();
        for name in &names {
            let worktree = roots.worktrees_root.join(format!("extra {name}"));
            add_detached_worktree(&clone, &worktree)?;
            added.push(worktree);
        }

        forget_tasks_and_first_clone(roots)?;

        prop_assert!(clone.exists());
        for worktree in &added {
            prop_assert!(worktree.exists(), "{}", worktree.display());
        }
    }

    #[test]
    fn test_list_linked_worktrees_property_skips_worktrees_already_gone(
        task_count in 1_usize..3,
    ) {
        let leftovers = create_leftovers(task_count)?;
        let planned_tasks = &leftovers.planned_tasks;
        let roots = &leftovers.roots;
        fs::remove_dir_all(&planned_tasks[0].plan.repositories[0].worktree)
            .map_err(|problem| fail_with(&problem))?;

        let addresses = forget_tasks_and_first_clone(roots)?;

        let left_addresses = list_addresses(&roots.cache_root)?;
        prop_assert_eq!(left_addresses, addresses[1..].to_vec());
    }

    #[test]
    fn test_is_inside_folder_property_never_follows_a_swapped_in_link(
        precious_text in "[a-z ]{1,20}",
    ) {
        let leftovers = create_leftovers(1)?;
        let planned_tasks = &leftovers.planned_tasks;
        let roots = &leftovers.roots;
        let temporary = leftovers.folders.temporary.path();
        let precious_folder = temporary.join(OUTSIDE_FOLDER_NAME);
        fs::create_dir_all(&precious_folder)
            .map_err(|problem| fail_with(&problem))?;
        let precious_file = precious_folder.join(PRECIOUS_FILE);
        fs::write(&precious_file, &precious_text)
            .map_err(|problem| fail_with(&problem))?;
        let worktree = &planned_tasks[0].plan.repositories[0].worktree;
        fs::remove_dir_all(worktree).map_err(|problem| fail_with(&problem))?;
        symlink(&precious_folder, worktree)
            .map_err(|problem| fail_with(&problem))?;

        forget_tasks_and_first_clone(roots)?;

        let kept_text =
            fs::read_to_string(&precious_file)
                .map_err(|problem| fail_with(&problem))?;
        prop_assert_eq!(kept_text, precious_text);
    }
}
