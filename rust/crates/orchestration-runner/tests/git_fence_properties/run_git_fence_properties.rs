use proptest::prelude::*;

use crate::folder_cases::{folder_case_strategy, shape_without_git_strategy};
use crate::outer_guard::{FENCE_CASES, OuterGuard, fail};
use crate::runner_operations::{operation_strategy, run_operation};

const MISSING_REFUSAL: &str = "the folder without a repository was accepted";

proptest! {
    #![proptest_config(ProptestConfig::with_cases(FENCE_CASES))]

    #[test]
    fn test_run_git_property_refusal_names_the_refused_folder(
        folder in folder_case_strategy(shape_without_git_strategy()),
        operation in operation_strategy(),
    ) {
        let guard = OuterGuard::build(&folder)?;

        let outcome = run_operation(operation, &guard.working_folder)?;

        let Err(refusal) = outcome else {
            return Err(fail(MISSING_REFUSAL));
        };
        let folder_text = guard.working_folder.display().to_string();
        prop_assert!(refusal.to_string().contains(&folder_text));
    }
}
