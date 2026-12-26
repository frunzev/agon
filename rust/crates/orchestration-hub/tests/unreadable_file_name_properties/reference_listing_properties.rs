use std::collections::BTreeSet;
use std::fs;

use orchestration_hub::branch_names::TASK_BRANCH_PREFIX;
use proptest::prelude::*;

use crate::protection_and_paths_properties::hook_running::to_case_error;
use crate::protection_and_paths_properties::repository_copies::{
    CaseResult, RepositoryCopy, list_branches,
};
use crate::unreadable_file_name_properties::marked_repository::create_marked_repository;
use crate::unreadable_file_name_properties::raw_trees::{
    RAW_TREE_CASES, any_unreadable_names,
};

const PACKED_REFERENCES_FILE: &str = ".git/packed-refs";
const LOCAL_REFERENCE_PREFIX: &[u8] = b"refs/heads/";
const REMOTE_REFERENCE_PREFIX: &[u8] = b"refs/remotes/origin/";

fn any_branch_names() -> impl Strategy<Value = BTreeSet<String>> {
    let plain = "b-[a-z0-9]{0,6}";
    let task = "t-[a-z0-9]{0,6}"
        .prop_map(|name| format!("{TASK_BRANCH_PREFIX}{name}"));
    proptest::collection::btree_set(
        prop_oneof![plain.boxed(), task.boxed()],
        0..4,
    )
}

fn pack_unreadable_references(
    copy: &RepositoryCopy,
    commit: &str,
    names: &BTreeSet<Vec<u8>>,
) -> CaseResult<()> {
    let mut packed = Vec::new();
    for name in names {
        for prefix in [LOCAL_REFERENCE_PREFIX, REMOTE_REFERENCE_PREFIX] {
            packed.extend_from_slice(commit.as_bytes());
            packed.push(b' ');
            packed.extend_from_slice(prefix);
            packed.extend_from_slice(name);
            packed.push(b'\n');
        }
    }
    let packed_references = copy.root.join(PACKED_REFERENCES_FILE);
    fs::write(packed_references, packed).map_err(to_case_error)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(RAW_TREE_CASES))]

    #[test]
    fn test_list_references_property_unreadable_references_hide_nothing(
        names in any_branch_names(),
        unreadable in any_unreadable_names(),
    ) {
        let (copy, commit) = create_marked_repository(&names)?;
        let before = list_branches(&copy.open_reader()?)?;

        pack_unreadable_references(&copy, &commit, &unreadable)?;
        let after = list_branches(&copy.open_reader()?)?;

        prop_assert_eq!(after, before);
    }
}
