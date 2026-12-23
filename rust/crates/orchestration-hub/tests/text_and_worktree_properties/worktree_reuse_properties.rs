use std::fs;

use orchestration_hub::clone_locks::CloneLocks;
use orchestration_hub::workspace_mounts::GIT_DIRECTORY_NAME;
use orchestration_hub::worktrees::{
    WorktreeError, WorktreeOrigin, create_worktrees,
};
use proptest::prelude::*;

use crate::hub_files_and_terminal_properties::held_folders::to_case_error;
use crate::text_and_worktree_properties::worktree_folders::{
    GIT_CASES, any_task_shape, create, create_new_task, create_shaped_task,
    create_task_with_work, git, plan_new_task,
};
use crate::worktree_support::{any_hostile_title, any_lifetime};

const FIRST_TASK: u128 = 0x3333_0000_0000_4000_8000_0000_0000_0003;
const SECOND_TASK: u128 = 0x4444_0000_0000_4000_8000_0000_0000_0004;
const CLONE_MARKER: &str = "kept-by-the-test";

proptest! {
    #![proptest_config(ProptestConfig::with_cases(GIT_CASES))]

    #[test]
    fn test_is_git_checkout_property_checkouts_are_reused_without_origin(
        shape in any_task_shape(),
    ) {
        let task = create_shaped_task(FIRST_TASK, &shape)?;
        let plan = &task.plan;
        for origin in &task.origins {
            fs::remove_dir_all(origin).map_err(to_case_error)?;
        }

        let again = create(plan)?;

        for worktree in &again.worktrees {
            prop_assert_eq!(worktree.origin, WorktreeOrigin::Reused);
        }
    }

    #[test]
    fn test_is_git_checkout_property_cached_clones_are_fetched_not_cloned(
        title in any_hostile_title(),
        lifetime in any_lifetime(),
    ) {
        let task = create_new_task(FIRST_TASK, &title, lifetime, 1)?;
        let cached_clone = &task.plan.repositories[0].cached_clone;
        let marker = cached_clone.join(GIT_DIRECTORY_NAME).join(CLONE_MARKER);
        fs::write(&marker, "marker").map_err(to_case_error)?;

        let second = task.plan_sibling(SECOND_TASK, &title, lifetime)?;
        let prepared = create(&second)?;

        prop_assert_eq!(prepared.worktrees[0].origin, WorktreeOrigin::Created);
        prop_assert!(marker.is_file());
    }

    #[test]
    fn test_is_git_checkout_property_a_deleted_worktree_keeps_its_work(
        title in any_hostile_title(),
        lifetime in any_lifetime(),
        note in "[a-z]{1,20}",
    ) {
        let task =
            create_task_with_work(FIRST_TASK, &title, lifetime, &note)?;
        let plan = &task.plan;
        let worktree = task.first_worktree();
        let work_commit = git(worktree, &["rev-parse", "HEAD"])?;
        fs::remove_dir_all(worktree).map_err(to_case_error)?;

        let again = create_worktrees(plan, &CloneLocks::default());

        let cached_clone = &plan.repositories[0].cached_clone;
        let branch_commit = git(cached_clone, &["rev-parse", &plan.branch])?;
        prop_assert_eq!(&branch_commit, &work_commit);
        let is_git_failure =
            matches!(again, Err(WorktreeError::GitFailed { .. }));
        prop_assert!(again.is_ok() || is_git_failure, "{:?}", again);
    }

    #[test]
    fn test_fetch_command_property_later_tasks_see_origin_branches_change(
        title in any_hostile_title(),
        lifetime in any_lifetime(),
        (gone_branch, new_branch) in ("gone-[a-z]{1,6}", "new-[a-z]{1,6}"),
    ) {
        let task = plan_new_task(FIRST_TASK, &title, lifetime, 1)?;
        let origin = &task.origins[0];
        git(origin, &["branch", &gone_branch])?;
        create(&task.plan)?;
        git(origin, &["branch", "-D", &gone_branch])?;
        git(origin, &["branch", &new_branch])?;

        let second = task.plan_sibling(SECOND_TASK, &title, lifetime)?;
        create(&second)?;

        let cached_clone = &second.repositories[0].cached_clone;
        let remote_branches = git(
            cached_clone,
            &["for-each-ref", "--format=%(refname:short)", "refs/remotes"],
        )?;
        let listed: Vec<&str> = remote_branches.lines().collect();
        let gone = format!("origin/{gone_branch}");
        let new = format!("origin/{new_branch}");
        prop_assert!(!listed.contains(&gone.as_str()), "{:?}", listed);
        prop_assert!(listed.contains(&new.as_str()), "{:?}", listed);
    }
}
