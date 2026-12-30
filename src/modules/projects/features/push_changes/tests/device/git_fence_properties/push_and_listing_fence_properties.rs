use proptest::prelude::*;

use crate::push_changes::device::git_fence_properties::folder_cases::{
    FolderCase, folder_case_strategy, refused_shape_strategy,
};
use crate::push_changes::device::git_fence_properties::outer_guard::{
    FENCE_CASES, GUARD_WORK_SUBJECT, OuterGuard,
};
use crate::push_changes::device::git_fence_properties::runner_operations::{
    list_unpushed_commits, push_task_branch,
};

fn check_push_is_fenced(folder: &FolderCase) -> Result<(), TestCaseError> {
    let guard = OuterGuard::build(folder)?;
    let state_before = guard.read_state()?;

    let pushed = push_task_branch(&guard.working_folder)?;

    prop_assert!(pushed.is_err(), "{:?}", pushed);
    prop_assert_eq!(guard.read_state()?, state_before);
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(FENCE_CASES))]

    #[test]
    fn test_list_unpushed_commits_property_never_lists_outer_commits(
        folder in folder_case_strategy(refused_shape_strategy()),
    ) {
        let guard = OuterGuard::build(&folder)?;

        let listing = list_unpushed_commits(&guard.working_folder)?;

        let listed_commits = listing.as_deref().unwrap_or_default().concat();
        let has_outer_work = listed_commits.contains(GUARD_WORK_SUBJECT);
        prop_assert!(!has_outer_work, "{:?}", listing);
        prop_assert!(listing.is_err(), "{:?}", listing);
    }

    #[test]
    fn test_push_branch_property_never_pushes_from_the_outer_repository(
        folder in folder_case_strategy(refused_shape_strategy()),
    ) {
        check_push_is_fenced(&folder)?;
    }
}
