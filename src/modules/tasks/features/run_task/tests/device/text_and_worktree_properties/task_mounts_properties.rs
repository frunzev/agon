use agon_modules::tasks::find_task_mounts;
use proptest::prelude::*;

use crate::support::hub_files_and_terminal_properties::held_folders::to_case_error;
use crate::support::text_and_worktree_properties::worktree_folders::{
    GIT_CASES, any_task_shape, create, plan_shaped_task,
};

const TASK_NUMBER: u128 = 1;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(GIT_CASES))]

    #[test]
    fn test_find_task_mounts_property_finds_what_the_agent_got(
        shape in any_task_shape(),
    ) {
        let task = plan_shaped_task(TASK_NUMBER, &shape)?;
        let given = create(&task.plan)?.mounts;

        let found =
            find_task_mounts(&given.task_folder, &task.folders.cache_root)
                .map_err(to_case_error)?;

        let mut found_directories = Vec::new();
        for git_directory in found.git_directories {
            found_directories.push(git_directory.canonicalize()?);
        }
        found_directories.sort();
        let mut given_directories = given.git_directories;
        given_directories.sort();
        prop_assert_eq!(found_directories, given_directories);
        prop_assert_eq!(found.task_folder, given.task_folder);
    }
}
