use std::collections::BTreeSet;
use std::fs;

use agon_modules::projects::TASK_BRANCH_PREFIX;
use proptest::prelude::*;

use crate::support::protection_and_paths_properties::hook_running::to_case_error;
use crate::support::protection_and_paths_properties::repository_copies::{
    CaseResult, MAIN_BRANCH, REPOSITORY_CASES, RepositoryCopy, list_branches,
};
use crate::support::unreadable_file_name_properties::marked_repository::create_marked_repository;

const PACKED_REFERENCES_FILE: &str = ".git/packed-refs";
const LOCAL_REFERENCE_PREFIX: &str = "refs/heads/";
const REPLACEMENT_CHARACTER: char = '\u{FFFD}';

fn any_unreadable_name() -> impl Strategy<Value = Vec<u8>> {
    let invalid_byte = prop_oneof![0x80_u8..0xC2, 0xF5_u8..=0xFF];
    ("[a-z]{0,4}", invalid_byte, "[a-z]{0,4}").prop_map(
        |(before, invalid_byte, after)| {
            let mut name = before.into_bytes();
            name.push(invalid_byte);
            name.extend_from_slice(after.as_bytes());
            name
        },
    )
}

fn any_readable_names() -> impl Strategy<Value = BTreeSet<String>> {
    let plain = "[a-z][a-z0-9-]{0,6}";
    let task = plain.prop_map(|name| format!("{TASK_BRANCH_PREFIX}{name}"));
    proptest::collection::btree_set(
        prop_oneof![plain.boxed(), task.boxed()],
        0..4,
    )
    .prop_filter("names are neither main nor a branch folder", |names| {
        !names.contains(MAIN_BRANCH) && !names.contains("task")
    })
}

fn pack_unreadable_reference(
    copy: &RepositoryCopy,
    commit: &str,
    prefix: &str,
    name: &[u8],
) -> CaseResult<()> {
    let mut packed_line = format!("{commit} {prefix}").into_bytes();
    packed_line.extend_from_slice(name);
    packed_line.push(b'\n');
    let packed_references = copy.root.join(PACKED_REFERENCES_FILE);
    fs::write(packed_references, packed_line).map_err(to_case_error)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(REPOSITORY_CASES))]

    #[test]
    fn test_list_branches_property_unreadable_task_name_is_never_offered(
        names in any_readable_names(),
        unreadable in any_unreadable_name(),
    ) {
        let (copy, commit) = create_marked_repository(&names)?;
        let mut task_name = TASK_BRANCH_PREFIX.as_bytes().to_vec();
        task_name.extend_from_slice(&unreadable);
        pack_unreadable_reference(
            &copy, &commit, LOCAL_REFERENCE_PREFIX, &task_name,
        )?;

        let branches = list_branches(&copy.open_reader()?)?;

        let has_replacement = branches.branches.iter()
            .chain(&branches.task_branches)
            .any(|name| name.contains(REPLACEMENT_CHARACTER));
        prop_assert!(!has_replacement);
        let is_task = |name: &String| name.starts_with(TASK_BRANCH_PREFIX);
        let expected_tasks = names.iter().filter(|name| is_task(name)).count();
        prop_assert_eq!(branches.task_branches.len(), expected_tasks);
    }
}
