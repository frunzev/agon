use std::fs;
use std::path::{Path, PathBuf};

use agon_modules::tasks::{WorktreeLifetime, WorktreePlan, create_worktrees};
use agon_shared::git::{CloneLocks, WorktreeError};
use proptest::prelude::*;

use crate::support::hub_files_and_terminal_properties::held_folders::to_case_error;
use crate::support::text_and_worktree_properties::worktree_folders::{
    CaseResult, GIT_CASES, PreparedTask, create, plan_new_task,
};
use crate::support::worktree_support::{any_hostile_title, any_lifetime};

const TASK_NUMBER: u128 = 0x8888_0000_0000_4000_8000_0000_0000_0008;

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

proptest! {
    #![proptest_config(ProptestConfig::with_cases(GIT_CASES))]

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
}
