use std::fs;

use agon_modules::tasks::WorktreeOrigin;
use proptest::prelude::*;

use crate::support::hub_files_and_terminal_properties::held_folders::to_case_error;
use crate::support::text_and_worktree_properties::worktree_folders::{
    GIT_CASES, any_task_shape, create, create_shaped_task, git, plan_new_task,
};
use crate::support::worktree_support::{any_hostile_title, any_lifetime};

const FIRST_TASK: u128 = 0x3333_0000_0000_4000_8000_0000_0000_0003;
const SECOND_TASK: u128 = 0x4444_0000_0000_4000_8000_0000_0000_0004;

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
