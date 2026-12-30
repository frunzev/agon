use std::fs;

use agon_modules::tasks::WorktreeOrigin;
use agon_shared::git::GIT_DIRECTORY_NAME;
use proptest::prelude::*;

use crate::run_task::device::worktree_recovery_properties::recovered_task::{
    commit_in_new_task, recover_lost_task,
};
use crate::run_task::device::worktree_recovery_properties::recovery_support::{
    branch_commit, head_commit, read_text, try_create,
};
use crate::support::hub_files_and_terminal_properties::held_folders::to_case_error;
use crate::support::text_and_worktree_properties::worktree_folders::{
    GIT_CASES, create,
};
use crate::support::worktree_support::{any_hostile_title, any_lifetime};

const PRECIOUS_FILE_NAME: &str = "precious.txt";

proptest! {
    #![proptest_config(ProptestConfig::with_cases(GIT_CASES))]

    #[test]
    fn test_create_worktrees_property_returned_worktree_is_reused_next(
        title in any_hostile_title(),
        lifetime in any_lifetime(),
        note in "[a-z]{1,20}",
    ) {
        let (task, work_commit, recovery) =
            recover_lost_task(&title, lifetime, &note)?;
        recovery.map_err(to_case_error)?;
        let plan = &task.plan;

        let third = create(plan)?;

        prop_assert_eq!(third.worktrees[0].origin, WorktreeOrigin::Reused);
        let real_task_folder =
            plan.task_folder.canonicalize().map_err(to_case_error)?;
        prop_assert_eq!(&third.mounts.task_folder, &real_task_folder);
        prop_assert_eq!(head_commit(task.first_worktree())?, work_commit);
    }

    #[test]
    fn test_prepare_repository_worktree_property_filled_folder_is_left_alone(
        title in any_hostile_title(),
        lifetime in any_lifetime(),
        precious_text in "[a-z ]{1,30}",
    ) {
        let (task, work_commit) =
            commit_in_new_task(&title, lifetime, "work")?;
        let plan = &task.plan;
        let worktree = task.first_worktree();
        let checkout_link = worktree.join(GIT_DIRECTORY_NAME);
        fs::remove_file(&checkout_link).map_err(to_case_error)?;
        let precious_file = worktree.join(PRECIOUS_FILE_NAME);
        fs::write(&precious_file, &precious_text).map_err(to_case_error)?;

        let again = try_create(plan);

        prop_assert!(again.is_err(), "{:?}", again);
        prop_assert_eq!(read_text(&precious_file)?, precious_text);
        prop_assert!(!checkout_link.exists());
        prop_assert_eq!(branch_commit(plan, 0)?, work_commit);
    }
}
