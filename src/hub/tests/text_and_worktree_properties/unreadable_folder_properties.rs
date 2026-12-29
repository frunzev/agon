use std::fs;
use std::os::unix::fs::symlink;
use std::path::PathBuf;

use orchestration_hub::clone_locks::CloneLocks;
use orchestration_hub::clone_worktrees::CloneWorktree;
use orchestration_hub::git_folder_escapes::{
    GitFolderProblem, refuse_git_folder_escapes,
};
use orchestration_hub::leftover_removal::remove_unused_clones;
use orchestration_hub::workspace_mounts::GIT_DIRECTORY_NAME;
use orchestration_hub::worktree_roots::WorktreeRoots;
use orchestration_hub::worktrees::{WorktreeError, create_worktrees};
use proptest::prelude::*;
use tempfile::TempDir;

use crate::hub_files_and_terminal_properties::held_folders::{
    any_address, to_case_error,
};
use crate::text_and_worktree_properties::locked_folder::LockedFolder;
use crate::text_and_worktree_properties::worktree_folders::{
    CaseResult, GIT_CASES, create_new_task,
};
use crate::worktree_support::{any_hostile_title, any_lifetime};

const FIRST_TASK: u128 = 0x9999_0000_0000_4000_8000_0000_0000_0009;
const HOOKS_FOLDER_NAME: &str = "hooks";

fn create_file_in(temporary: &TempDir, name: &str) -> CaseResult<PathBuf> {
    let file = temporary.path().join(name);
    fs::write(&file, name).map_err(to_case_error)?;
    Ok(file)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(GIT_CASES))]

    #[test]
    fn test_read_worktree_record_property_a_linked_entry_is_no_record(
        record_name in "[a-z]{1,12}",
    ) {
        let temporary = TempDir::new().map_err(to_case_error)?;
        let record = create_file_in(&temporary, &record_name)?;
        let folder = temporary.path().join("a worktree");
        let clone_git_folder = temporary.path().join("a clone");
        for created in [&folder, &clone_git_folder] {
            fs::create_dir(created).map_err(to_case_error)?;
        }
        symlink(record, folder.join(GIT_DIRECTORY_NAME))
            .map_err(to_case_error)?;
        let worktree = CloneWorktree {
            folder,
            clone_git_folder,
        };

        prop_assert_eq!(worktree.find_git_folder(), None);
    }

    #[test]
    fn test_refuse_git_folder_escapes_property_a_file_is_unreadable(
        file_name in "[a-z]{1,12}",
    ) {
        let temporary = TempDir::new().map_err(to_case_error)?;
        let file = create_file_in(&temporary, &file_name)?;

        let checked = refuse_git_folder_escapes(&file);

        let is_told = matches!(
            &checked,
            Err(GitFolderProblem::Unreadable { folder, .. })
                if *folder == file
        );
        prop_assert!(is_told, "{checked:?}");
    }

    #[test]
    fn test_remove_unused_clones_property_an_unreadable_cache_is_told(
        address in any_address(),
        file_name in "[a-z]{1,12}",
    ) {
        let temporary = TempDir::new().map_err(to_case_error)?;
        let roots = WorktreeRoots {
            cache_root: create_file_in(&temporary, &file_name)?,
            worktrees_root: temporary.path().join("the worktrees"),
        };

        let problems = remove_unused_clones(&roots, &[address]);

        prop_assert_eq!(problems.len(), 1);
    }

    #[test]
    fn test_make_git_settings_protectable_property_needs_a_hooks_folder(
        title in any_hostile_title(),
        lifetime in any_lifetime(),
    ) {
        let task = create_new_task(FIRST_TASK, &title, lifetime, 1)?;
        let cached_clone = &task.plan.repositories[0].cached_clone;
        let git_folder = cached_clone
            .join(GIT_DIRECTORY_NAME)
            .canonicalize()
            .map_err(to_case_error)?;
        let hooks_folder = git_folder.join(HOOKS_FOLDER_NAME);
        fs::remove_dir_all(&hooks_folder).map_err(to_case_error)?;
        let _locked_git_folder = LockedFolder::create(&git_folder)?;

        let creation = create_worktrees(&task.plan, &CloneLocks::default());

        let is_told = matches!(
            &creation,
            Err(WorktreeError::ChangeFolder { path, .. })
                if *path == hooks_folder
        );
        prop_assert!(is_told, "{creation:?}");
    }
}
