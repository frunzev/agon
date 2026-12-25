use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Component, Path, PathBuf};

use orchestration_hub::clone_locks::CloneLocks;
use orchestration_hub::worktree_plan::{WorktreeLifetime, WorktreePlan};
use orchestration_hub::worktrees::{WorktreeError, create_worktrees};
use proptest::prelude::*;

use crate::git_support::RunnerFolders;
use crate::hub_files_and_terminal_properties::held_folders::to_case_error;
use crate::text_and_worktree_properties::worktree_folders::{
    CaseResult, GIT_CASES, PreparedTask, create, create_origins,
    plan_new_task, plan_task, prepare_folders,
};
use crate::worktree_support::{any_hostile_title, any_lifetime};

const TASK_NUMBER: u128 = 0x8888_0000_0000_4000_8000_0000_0000_0008;
const KEPT_FILE_NAME: &str = "kept.txt";
const REAL_ROOTS_FOLDER: &str = "real-roots";
const LINKED_ROOTS_FOLDER: &str = "linked-roots";
const CACHE_FOLDER_NAME: &str = "cache";
const WORKTREES_FOLDER_NAME: &str = "worktrees";

#[derive(Clone, Copy, Debug)]
enum BlockedPlace {
    TaskFolder,
    Worktree,
}

fn any_blocked_place() -> impl Strategy<Value = BlockedPlace> {
    prop_oneof![Just(BlockedPlace::TaskFolder), Just(BlockedPlace::Worktree)]
}

fn blocked_path(
    plan: &WorktreePlan,
    blocked_place: BlockedPlace,
) -> CaseResult<PathBuf> {
    let path = match blocked_place {
        BlockedPlace::TaskFolder => &plan.task_folder,
        BlockedPlace::Worktree => &plan.repositories[0].worktree,
    };
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(to_case_error)?;
    }
    Ok(path.clone())
}

fn plan_blocked_task(
    title: &str,
    lifetime: WorktreeLifetime,
    blocked_place: BlockedPlace,
) -> CaseResult<(PreparedTask, PathBuf)> {
    let task = plan_new_task(TASK_NUMBER, title, lifetime, 1)?;
    let blocked = blocked_path(&task.plan, blocked_place)?;
    Ok((task, blocked))
}

fn expect_blocked(plan: &WorktreePlan, blocked: &Path) -> CaseResult<()> {
    let creation = create_worktrees(plan, &CloneLocks::default());
    let Err(WorktreeError::BlockedFolder(path)) = creation else {
        return Err(to_case_error(format!("{creation:?}")));
    };
    if path != blocked {
        let problem =
            format!("{} is not {}", path.display(), blocked.display());
        return Err(to_case_error(problem));
    }
    Ok(())
}

fn link_roots(folders: RunnerFolders) -> CaseResult<RunnerFolders> {
    let real = folders.temporary.path().join(REAL_ROOTS_FOLDER);
    let linked = folders.temporary.path().join(LINKED_ROOTS_FOLDER);
    fs::create_dir_all(&real).map_err(to_case_error)?;
    symlink(&real, &linked).map_err(to_case_error)?;
    Ok(RunnerFolders {
        cache_root: linked.join(CACHE_FOLDER_NAME),
        worktrees_root: linked.join(WORKTREES_FOLDER_NAME),
        temporary: folders.temporary,
    })
}

fn dot_roots(folders: RunnerFolders) -> RunnerFolders {
    let dotted = folders.temporary.path().join(".");
    RunnerFolders {
        cache_root: dotted.join(CACHE_FOLDER_NAME),
        worktrees_root: dotted.join(WORKTREES_FOLDER_NAME),
        temporary: folders.temporary,
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(GIT_CASES))]

    #[test]
    fn test_ensure_not_blocked_property_a_dangling_link_blocks(
        title in any_hostile_title(),
        lifetime in any_lifetime(),
        blocked_place in any_blocked_place(),
    ) {
        let (task, blocked) =
            plan_blocked_task(&title, lifetime, blocked_place)?;
        let missing_target = task.folders.temporary.path().join("nowhere");
        symlink(&missing_target, &blocked).map_err(to_case_error)?;

        expect_blocked(&task.plan, &blocked)?;

        prop_assert!(!missing_target.exists());
    }

    #[test]
    fn test_ensure_not_blocked_property_a_linked_folder_is_left_alone(
        title in any_hostile_title(),
        lifetime in any_lifetime(),
        blocked_place in any_blocked_place(),
        content in "[a-z]{0,20}",
    ) {
        let (task, blocked) =
            plan_blocked_task(&title, lifetime, blocked_place)?;
        let target = task.folders.temporary.path().join("target");
        fs::create_dir_all(&target).map_err(to_case_error)?;
        fs::write(target.join(KEPT_FILE_NAME), &content)
            .map_err(to_case_error)?;
        symlink(&target, &blocked).map_err(to_case_error)?;

        expect_blocked(&task.plan, &blocked)?;

        let names: Vec<_> = fs::read_dir(&target)
            .map_err(to_case_error)?
            .filter_map(Result::ok)
            .map(|entry| entry.file_name())
            .collect();
        prop_assert_eq!(names, vec![std::ffi::OsString::from(KEPT_FILE_NAME)]);
    }

    #[test]
    fn test_ensure_not_blocked_property_a_file_keeps_its_content(
        title in any_hostile_title(),
        lifetime in any_lifetime(),
        blocked_place in any_blocked_place(),
        content in "[a-z]{0,20}",
    ) {
        let (task, blocked) =
            plan_blocked_task(&title, lifetime, blocked_place)?;
        fs::write(&blocked, &content).map_err(to_case_error)?;

        expect_blocked(&task.plan, &blocked)?;

        let kept = fs::read_to_string(&blocked).map_err(to_case_error)?;
        prop_assert_eq!(kept, content);
    }

    #[test]
    fn test_resolve_folder_property_mounts_name_the_folders_behind_links(
        title in any_hostile_title(),
        lifetime in any_lifetime(),
    ) {
        let folders = prepare_folders()?;
        let origins = create_origins(&folders, 1)?;
        let linked_folders = link_roots(folders)?;
        let plan = plan_task(
            &linked_folders,
            TASK_NUMBER,
            &title,
            lifetime,
            &origins,
        )?;

        let prepared = create(&plan)?;

        let real_task_folder =
            plan.task_folder.canonicalize().map_err(to_case_error)?;
        prop_assert_eq!(&prepared.mounts.task_folder, &real_task_folder);
        for project_folder in &prepared.mounts.project_folders {
            prop_assert!(real_task_folder.join(project_folder).is_dir());
        }
        let folder_count = prepared.mounts.project_folders.len();
        prop_assert_eq!(folder_count, plan.repositories.len());
        let all_mounts = prepared
            .mounts
            .git_directories
            .iter()
            .chain(std::iter::once(&prepared.mounts.task_folder));
        for mount in all_mounts {
            let is_linked = mount.components().any(|component| {
                component == Component::Normal(LINKED_ROOTS_FOLDER.as_ref())
            });
            prop_assert!(!is_linked, "{:?}", mount);
            prop_assert!(mount.is_dir());
        }
    }

    #[test]
    fn test_resolve_folder_property_mounted_folders_are_absolute_and_real(
        title in any_hostile_title(),
        lifetime in any_lifetime(),
    ) {
        let task = plan_new_task(TASK_NUMBER, &title, lifetime, 1)?;
        let plan = &task.plan;

        let prepared = create(plan)?;

        let all_mounts = prepared
            .mounts
            .git_directories
            .iter()
            .chain(std::iter::once(&prepared.mounts.task_folder));
        for mount in all_mounts {
            prop_assert!(mount.is_absolute());
            let resolved = mount.canonicalize().map_err(to_case_error)?;
            prop_assert_eq!(&resolved, mount);
        }
    }

    #[test]
    fn test_resolve_folder_property_dotted_roots_mount_plain_folders(
        title in any_hostile_title(),
        lifetime in any_lifetime(),
    ) {
        let folders = prepare_folders()?;
        let origins = create_origins(&folders, 1)?;
        let plain_worktrees_root = folders.worktrees_root.clone();
        let dotted = dot_roots(folders);
        let plan =
            plan_task(&dotted, TASK_NUMBER, &title, lifetime, &origins)?;

        let prepared = create(&plan)?;

        let folder_name = plan.task_folder.file_name().unwrap_or_default();
        let plain_task_folder = plain_worktrees_root
            .join(folder_name)
            .canonicalize()
            .map_err(to_case_error)?;
        prop_assert_eq!(prepared.mounts.task_folder, plain_task_folder);
    }
}
