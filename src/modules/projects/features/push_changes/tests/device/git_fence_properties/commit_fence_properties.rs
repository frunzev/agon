use std::fs;

use agon_shared::git::GitError;
use proptest::prelude::*;

use crate::push_changes::device::git_fence_properties::folder_cases::{
    folder_case_strategy, shape_without_git_strategy,
};
use crate::push_changes::device::git_fence_properties::outer_guard::{
    FENCE_CASES, OuterGuard, fail,
};
use crate::push_changes::device::git_fence_properties::runner_operations::commit_changes;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(FENCE_CASES))]

    #[test]
    fn test_commit_uncommitted_changes_property_refuses_a_folder_without_git(
        folder in folder_case_strategy(shape_without_git_strategy()),
    ) {
        let guard = OuterGuard::build(&folder)?;
        let state_before = guard.read_state()?;

        let committed = commit_changes(&guard.working_folder)?;

        let is_refused =
            matches!(committed, Err(GitError::NoOwnRepository(_)));
        prop_assert!(is_refused, "{:?}", committed);
        prop_assert_eq!(guard.read_state()?, state_before);
        for (file_name, file_text) in &folder.files {
            let kept_path = guard.working_folder.join(file_name);
            let kept_text = fs::read_to_string(kept_path).map_err(fail)?;
            prop_assert_eq!(&kept_text, file_text);
        }
    }
}
