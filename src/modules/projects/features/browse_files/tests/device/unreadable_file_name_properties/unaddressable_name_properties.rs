use std::collections::BTreeSet;

use proptest::prelude::*;

use crate::browse_files::device::unreadable_file_name_properties::raw_trees::{
    RAW_TREE_CASES, RawTree, any_readable_names, commit_raw_tree, files_named,
    list_root, listed_names, readable_files,
};
use crate::support::protection_and_paths_properties::repository_copies::MAIN_BRANCH;

const HIDDEN_CONTENT: &[u8] = b"hidden";

fn any_control_character() -> impl Strategy<Value = char> {
    prop_oneof![
        proptest::char::range('\u{1}', '\u{1F}'),
        Just('\u{7F}'),
        proptest::char::range('\u{80}', '\u{9F}'),
    ]
}

fn any_control_character_name() -> impl Strategy<Value = String> {
    ("[a-z]{0,3}", any_control_character(), "[a-z]{0,3}").prop_map(
        |(before, control_character, after)| {
            format!("{before}{control_character}{after}")
        },
    )
}

fn as_byte_names(names: &BTreeSet<String>) -> BTreeSet<Vec<u8>> {
    let mut byte_names = BTreeSet::new();
    for name in names {
        byte_names.insert(name.clone().into_bytes());
    }
    byte_names
}

fn tree_with_hidden(
    readable: &BTreeSet<String>,
    hidden: &BTreeSet<String>,
) -> RawTree {
    let mut tree = readable_files(readable);
    tree.extend(files_named(&as_byte_names(hidden), HIDDEN_CONTENT));
    tree
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(RAW_TREE_CASES))]

    #[test]
    fn test_is_addressable_name_property_control_names_are_hidden(
        readable in any_readable_names(),
        hidden in proptest::collection::btree_set(
            any_control_character_name(),
            1..4,
        ),
    ) {
        let copy = commit_raw_tree(&tree_with_hidden(&readable, &hidden))?;
        let reader = copy.open_reader()?;

        let entries = list_root(&reader)?;

        prop_assert_eq!(listed_names(&entries), readable);
        for name in &hidden {
            let read = reader.read_file(MAIN_BRANCH, name);
            prop_assert!(read.is_err(), "{:?}", read);
        }
    }
}
