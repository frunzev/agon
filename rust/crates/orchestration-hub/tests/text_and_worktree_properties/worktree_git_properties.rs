use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use orchestration_core::identifiers::TaskId;
use orchestration_hub::cached_clones::cached_clone_folder;
use orchestration_hub::held_work::{HeldWork, TaskBranch, list_held_work};
use orchestration_hub::leftover_removal::remove_forgotten_tasks;
use orchestration_hub::workspace_mounts::GIT_DIRECTORY_NAME;
use orchestration_hub::worktree_roots::WorktreeRoots;
use proptest::prelude::*;

use crate::hub_files_and_terminal_properties::held_folders::{
    HeldFolders, TASK_BRANCH_PREFIX, any_address, any_slug, any_task_id,
    create_cached_clone, create_held_folders, task_folder_name, to_case_error,
};
use crate::text_and_worktree_properties::worktree_folders::{
    CaseResult, GIT_CASES, branch_exists, git,
};

const ENCLOSING_FOLDER_NAME: &str = "enclosing";

struct EnclosedClone {
    _folders: HeldFolders,
    enclosing: PathBuf,
    branch: String,
    cached_clone: PathBuf,
}

fn create_enclosing_repository(
    folder: &Path,
    branch: &str,
) -> CaseResult<PathBuf> {
    let enclosing = folder.join(ENCLOSING_FOLDER_NAME);
    fs::create_dir_all(&enclosing).map_err(to_case_error)?;
    git(&enclosing, &["init", "--quiet", "--initial-branch=main"])?;
    git(
        &enclosing,
        &["commit", "--quiet", "--allow-empty", "-m", "Start"],
    )?;
    git(&enclosing, &["branch", branch])?;
    Ok(enclosing)
}

fn roots_inside(folder: &Path) -> WorktreeRoots {
    WorktreeRoots {
        cache_root: folder.join("cache"),
        worktrees_root: folder.join("worktrees"),
    }
}

fn create_enclosed_clone(
    address: &str,
    slug: &str,
    task_id: TaskId,
) -> CaseResult<EnclosedClone> {
    let folders = create_held_folders().map_err(to_case_error)?;
    let folder_name = task_folder_name(slug, task_id);
    let branch = format!("{TASK_BRANCH_PREFIX}{folder_name}");
    let enclosing =
        create_enclosing_repository(folders.temporary.path(), &branch)?;
    let cache_root = roots_inside(&enclosing).cache_root;
    let cached_clone = cached_clone_folder(&cache_root, address);
    fs::create_dir_all(cached_clone.join(GIT_DIRECTORY_NAME))
        .map_err(to_case_error)?;
    Ok(EnclosedClone {
        _folders: folders,
        enclosing,
        branch,
        cached_clone,
    })
}

fn list_branch_names(held_work: &HeldWork) -> BTreeSet<String> {
    let task_branches = held_work.task_branches.iter();
    task_branches
        .map(|task_branch| task_branch.branch.clone())
        .collect()
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(GIT_CASES))]

    #[test]
    fn test_read_git_output_property_lists_the_task_branches_git_holds(
        address in any_address(),
        tasks in
            proptest::collection::btree_map(any_task_id(), any_slug(), 0..4),
    ) {
        let folders = create_held_folders().map_err(to_case_error)?;
        let mut branches = Vec::new();
        for (task_id, slug) in &tasks {
            let name = task_folder_name(slug, *task_id);
            branches.push(format!("{TASK_BRANCH_PREFIX}{name}"));
        }
        create_cached_clone(&folders.roots.cache_root, &address, &branches)
            .map_err(to_case_error)?;

        let held_work = list_held_work(&folders.roots).map_err(to_case_error)?;

        let expected: BTreeSet<String> = branches.into_iter().collect();
        prop_assert_eq!(list_branch_names(&held_work), expected);
    }

    #[test]
    fn test_worktrees_run_git_property_never_touches_an_enclosing_repository(
        address in any_address(),
        task_id in any_task_id(),
        slug in any_slug(),
    ) {
        let enclosed = create_enclosed_clone(&address, &slug, task_id)?;
        let held_work = HeldWork {
            task_folders: Vec::new(),
            task_branches: vec![TaskBranch {
                cached_clone: enclosed.cached_clone,
                branch: enclosed.branch.clone(),
                task_id,
            }],
        };

        let removal =
            remove_forgotten_tasks(&held_work, &BTreeSet::from([task_id]));

        prop_assert!(removal.is_err());
        prop_assert!(branch_exists(&enclosed.enclosing, &enclosed.branch)?);
    }
}
