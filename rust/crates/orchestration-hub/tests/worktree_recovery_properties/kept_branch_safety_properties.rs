use std::path::Path;

use proptest::prelude::*;

use crate::hub_files_and_terminal_properties::held_folders::to_case_error;
use crate::text_and_worktree_properties::worktree_folders::{
    CaseResult, GIT_CASES, git,
};
use crate::worktree_recovery_properties::recovered_task::create_recovered_task;
use crate::worktree_recovery_properties::recovery_support::{
    delete_by_hand, try_create,
};
use crate::worktree_support::{any_hostile_title, any_lifetime};

const WORKTREE_LINE_PREFIX: &str = "worktree ";
const PRUNABLE_LINE_PREFIX: &str = "prunable";

fn list_worktree_records(cached_clone: &Path) -> CaseResult<Vec<String>> {
    let listing = git(cached_clone, &["worktree", "list", "--porcelain"])?;
    let mut records = Vec::new();
    for line in listing.lines() {
        records.push(line.to_owned());
    }
    Ok(records)
}

fn worktree_record_line(worktree: &Path) -> CaseResult<String> {
    let real_worktree = worktree.canonicalize().map_err(to_case_error)?;
    Ok(format!("{WORKTREE_LINE_PREFIX}{}", real_worktree.display()))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(GIT_CASES))]

    #[test]
    fn test_add_task_worktree_property_stale_record_is_pruned(
        title in any_hostile_title(),
        lifetime in any_lifetime(),
        loss_count in 1_usize..4,
    ) {
        let task = create_recovered_task(&title, lifetime, 1)?;
        let plan = &task.plan;
        let worktree = &plan.repositories[0].worktree;
        for _ in 0..loss_count {
            delete_by_hand(worktree)?;
            try_create(plan).map_err(to_case_error)?;
        }

        let cached_clone = &plan.repositories[0].cached_clone;
        let records = list_worktree_records(cached_clone)?;

        let record_line = worktree_record_line(worktree)?;
        let matching_count =
            records.iter().filter(|line| **line == record_line).count();
        prop_assert_eq!(matching_count, 1, "{:?}", records);
        let has_prunable = records
            .iter()
            .any(|line| line.starts_with(PRUNABLE_LINE_PREFIX));
        prop_assert!(!has_prunable, "{:?}", records);
    }
}
