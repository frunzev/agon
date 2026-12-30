use proptest::prelude::*;
use tempfile::TempDir;

use crate::support::error_description::describe;
use crate::support::git_origin::{create_local_origin, run_git};

const ORIGIN_CASES: u32 = 2;
const BRANCH_LISTING: [&str; 2] = ["branch", "--format=%(refname:short)"];

fn list_branches_of_two_origins(
    new_branch: &str,
) -> Result<(String, String), String> {
    let changed_root = TempDir::new().map_err(describe)?;
    let untouched_root = TempDir::new().map_err(describe)?;
    let changed = create_local_origin(changed_root.path())?;
    let untouched = create_local_origin(untouched_root.path())?;
    run_git(&changed, &["branch", new_branch, "main"])?;

    let changed_branches = run_git(&changed, &BRANCH_LISTING)?;
    let untouched_branches = run_git(&untouched, &BRANCH_LISTING)?;
    Ok((changed_branches, untouched_branches))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(ORIGIN_CASES))]

    #[test]
    fn test_create_local_origin_property_a_change_stays_in_its_origin(
        new_branch in "work-[a-z]{1,12}",
    ) {
        let listed_branches = list_branches_of_two_origins(&new_branch);

        let (changed_branches, untouched_branches) =
            listed_branches.map_err(TestCaseError::fail)?;
        prop_assert_eq!(changed_branches, format!("main\n{new_branch}"));
        prop_assert_eq!(untouched_branches, "main");
    }
}
