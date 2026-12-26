use orchestration_hub::clone_locks::CloneLocks;
use orchestration_hub::worktree_plan::WorktreePlan;
use orchestration_hub::worktrees::{
    WorktreeError, delete_task_branches, remove_worktrees,
};
use proptest::prelude::*;

use crate::hub_files_and_terminal_properties::held_folders::to_case_error;
use crate::text_and_worktree_properties::worktree_folders::{
    CaseResult, GIT_CASES, branch_exists, create, create_new_task,
    plan_new_task,
};
use crate::worktree_support::{any_hostile_title, any_lifetime};

const FIRST_TASK: u128 = 0x6666_0000_0000_4000_8000_0000_0000_0006;

fn remove(plan: &WorktreePlan) -> CaseResult<()> {
    remove_worktrees(plan, &CloneLocks::default()).map_err(to_case_error)
}

fn delete(plan: &WorktreePlan) -> Result<(), WorktreeError> {
    delete_task_branches(plan, &CloneLocks::default())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(GIT_CASES))]

    #[test]
    fn test_remove_worktrees_property_removing_again_is_harmless(
        title in any_hostile_title(),
        lifetime in any_lifetime(),
        is_ever_created in any::<bool>(),
    ) {
        let task = plan_new_task(FIRST_TASK, &title, lifetime, 1)?;
        let plan = &task.plan;
        if is_ever_created {
            create(plan)?;
        }

        remove(plan)?;
        remove(plan)?;

        prop_assert!(!plan.task_folder.exists());
    }

    #[test]
    fn test_delete_task_branches_property_a_checked_out_branch_is_kept(
        title in any_hostile_title(),
        lifetime in any_lifetime(),
    ) {
        let task = create_new_task(FIRST_TASK, &title, lifetime, 1)?;
        let plan = &task.plan;

        let deletion = delete(plan);

        let is_git_failure =
            matches!(deletion, Err(WorktreeError::GitFailed { .. }));
        prop_assert!(is_git_failure, "{:?}", deletion);
        let clone = &plan.repositories[0].cached_clone;
        prop_assert!(branch_exists(clone, &plan.branch)?);
        prop_assert!(
            plan.repositories[0].worktree.join("README.md").is_file()
        );
    }
}
