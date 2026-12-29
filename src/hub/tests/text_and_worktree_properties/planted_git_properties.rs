use std::collections::BTreeSet;
use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::{MetadataExt, symlink};
use std::path::PathBuf;

use orchestration_hub::clone_locks::CloneLocks;
use orchestration_hub::worktree_plan::WorktreeLifetime;
use orchestration_hub::worktrees::create_worktrees;
use proptest::prelude::*;
use proptest::sample::select;

use crate::hub_files_and_terminal_properties::held_folders::to_case_error;
use crate::planted_programs::plant_program;
use crate::text_and_worktree_properties::worktree_folders::{
    CaseResult, GIT_CASES, PreparedTask, branch_exists, create,
    create_new_task, forget_task, git,
};

const LIFETIME: WorktreeLifetime = WorktreeLifetime::PerTask;
const FIRST_TASK: u128 = 1;
const SECOND_TASK: u128 = 2;
const HOOKS_FOLDER: &str = "hooks";
const REFERENCE_HOOK: &str = "reference-transaction";
const CREATION_HOOKS: [&str; 2] = [REFERENCE_HOOK, "post-checkout"];
const EAGER_CLEAN_UP: [(&str, &str); 4] = [
    ("gc.autoDetach", "false"),
    ("gc.autoPackLimit", "1"),
    ("maintenance.autoDetach", "false"),
    ("maintenance.geometric-repack.auto", "-1"),
];

#[derive(Clone, Copy, Debug)]
enum SettingsDisguise {
    File,
    Link,
}

fn git_folder_of(task: &PreparedTask) -> PathBuf {
    task.plan.repositories[0].cached_clone.join(".git")
}

fn plant_hook(task: &PreparedTask, hook: &str) -> CaseResult<PathBuf> {
    let marker = task.folders.temporary.path().join("ran-on-the-host");
    let hooks_folder = git_folder_of(task).join(HOOKS_FOLDER);
    plant_program(&hooks_folder.join(hook), &marker).map_err(to_case_error)?;
    Ok(marker)
}

fn number_settings_file(task: &PreparedTask) -> CaseResult<u64> {
    let settings = git_folder_of(task).join("config");
    Ok(fs::metadata(settings).map_err(to_case_error)?.ino())
}

fn list_packs(task: &PreparedTask) -> CaseResult<BTreeSet<OsString>> {
    let pack_folder = git_folder_of(task).join("objects/pack");
    let mut packs = BTreeSet::new();
    for entry in fs::read_dir(pack_folder).map_err(to_case_error)? {
        packs.insert(entry.map_err(to_case_error)?.file_name());
    }
    Ok(packs)
}

fn check_disguised_settings_are_refused(
    name: &str,
    disguise: SettingsDisguise,
    title: &str,
) -> CaseResult<()> {
    let task = create_new_task(FIRST_TASK, title, LIFETIME, 1)?;
    let settings = git_folder_of(&task).join(name);
    let kept_settings = task.plan.task_folder.join("kept");
    fs::rename(&settings, &kept_settings).map_err(to_case_error)?;
    match disguise {
        SettingsDisguise::File if name == HOOKS_FOLDER => {
            fs::write(&settings, "").map_err(to_case_error)?;
        }
        _ => symlink(&kept_settings, &settings).map_err(to_case_error)?,
    }

    let created = create_worktrees(&task.plan, &CloneLocks::default());

    let Err(refusal) = created else {
        return Err(to_case_error("disguised settings were accepted"));
    };
    let settings_text = settings.display().to_string();
    prop_assert!(refusal.to_string().contains(&settings_text));
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(GIT_CASES))]

    #[test]
    fn test_create_worktrees_property_planted_hooks_never_run(
        hook in select(CREATION_HOOKS.to_vec()),
        title in "[a-z]{1,8}",
    ) {
        let task = create_new_task(FIRST_TASK, &title, LIFETIME, 1)?;
        let marker = plant_hook(&task, hook)?;
        let sibling = task.plan_sibling(SECOND_TASK, &title, LIFETIME)?;

        create(&sibling)?;

        prop_assert!(!marker.exists());
        let readme = sibling.repositories[0].worktree.join("README.md");
        prop_assert!(readme.exists());
        let clone = &task.plan.repositories[0].cached_clone;
        prop_assert!(branch_exists(clone, &sibling.branch)?);
    }

    #[test]
    fn test_remove_forgotten_tasks_property_planted_hooks_never_run(
        title in "[a-z]{1,8}",
    ) {
        let task = create_new_task(FIRST_TASK, &title, LIFETIME, 1)?;
        let marker = plant_hook(&task, REFERENCE_HOOK)?;

        forget_task(&task.folders, FIRST_TASK)?;

        prop_assert!(!marker.exists());
        let clone = &task.plan.repositories[0].cached_clone;
        prop_assert!(!branch_exists(clone, &task.plan.branch)?);
    }

    #[test]
    fn test_create_worktrees_property_the_settings_are_never_written_anew(
        title in "[a-z]{1,8}",
    ) {
        let task = create_new_task(FIRST_TASK, &title, LIFETIME, 1)?;
        let first_settings = number_settings_file(&task)?;
        let sibling = task.plan_sibling(SECOND_TASK, &title, LIFETIME)?;

        create(&sibling)?;
        prop_assert_eq!(number_settings_file(&task)?, first_settings);

        forget_task(&task.folders, FIRST_TASK)?;
        prop_assert_eq!(number_settings_file(&task)?, first_settings);
    }

    #[test]
    fn test_create_worktrees_property_the_objects_are_never_packed_anew(
        pack_count in 2_usize..4,
        title in "[a-z]{1,8}",
    ) {
        let task = create_new_task(FIRST_TASK, &title, LIFETIME, 1)?;
        let clone = &task.plan.repositories[0].cached_clone;
        for _ in 0..pack_count {
            let committing = ["commit", "--quiet", "--allow-empty", "-m", "A"];
            git(clone, &committing)?;
            git(clone, &["repack", "--quiet"])?;
        }
        for (name, choice) in EAGER_CLEAN_UP {
            git(clone, &["config", name, choice])?;
        }
        let packs = list_packs(&task)?;
        let sibling = task.plan_sibling(SECOND_TASK, &title, LIFETIME)?;

        create(&sibling)?;

        prop_assert_eq!(list_packs(&task)?, packs);
    }

    #[test]
    fn test_create_worktrees_property_a_lost_hooks_folder_comes_back(
        title in "[a-z]{1,8}",
        repository_count in 1_usize..3,
    ) {
        let task =
            create_new_task(FIRST_TASK, &title, LIFETIME, repository_count)?;
        for repository in &task.plan.repositories {
            let hooks = repository.cached_clone.join(".git/hooks");
            fs::remove_dir_all(hooks).map_err(to_case_error)?;
        }

        let prepared = create(&task.plan)?;

        for git_directory in &prepared.mounts.git_directories {
            prop_assert!(git_directory.join(HOOKS_FOLDER).is_dir());
        }
    }

    #[test]
    fn test_create_worktrees_property_disguised_git_settings_are_refused(
        disguise in prop_oneof![
            Just(SettingsDisguise::File),
            Just(SettingsDisguise::Link),
        ],
        title in "[a-z]{1,8}",
    ) {
        for name in [HOOKS_FOLDER, "config"] {
            check_disguised_settings_are_refused(name, disguise, &title)?;
        }
    }
}
