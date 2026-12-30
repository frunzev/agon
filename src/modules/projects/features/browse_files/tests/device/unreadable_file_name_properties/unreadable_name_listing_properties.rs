use std::collections::BTreeSet;

use proptest::prelude::*;

use crate::browse_files::device::unreadable_file_name_properties::raw_trees::{
    RAW_TREE_CASES, RawTree, any_readable_names, any_unreadable_names,
    commit_raw_tree, files_named, list_root, listed_names, read_main_text,
    readable_files,
};

const HIDDEN_CONTENT: &[u8] = b"hidden";
const LOSSY_TWIN_STEM: &str = "twin";
const REPLACEMENT_CHARACTER: char = '\u{FFFD}';
const SHOWN_TWIN_CONTENT: &str = "shown twin";

fn mixed_tree(
    readable: &BTreeSet<String>,
    unreadable: &BTreeSet<Vec<u8>>,
) -> RawTree {
    let mut tree = readable_files(readable);
    tree.extend(files_named(unreadable, HIDDEN_CONTENT));
    tree
}

fn any_lossy_twins() -> impl Strategy<Value = BTreeSet<Vec<u8>>> {
    let invalid_byte = prop_oneof![0x80_u8..0xC2, 0xF5_u8..=0xFF];
    proptest::collection::btree_set(invalid_byte, 2..5).prop_map(|bytes| {
        let mut twins = BTreeSet::new();
        for byte in bytes {
            let mut name = LOSSY_TWIN_STEM.as_bytes().to_vec();
            name.push(byte);
            twins.insert(name);
        }
        twins
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(RAW_TREE_CASES))]

    #[test]
    fn test_read_tree_property_unreadable_names_are_never_listed(
        readable in any_readable_names(),
        unreadable in any_unreadable_names(),
    ) {
        let copy = commit_raw_tree(&mixed_tree(&readable, &unreadable))?;
        let reader = copy.open_reader()?;

        let entries = list_root(&reader)?;

        prop_assert_eq!(entries.len(), readable.len(), "{:?}", entries);
        prop_assert_eq!(listed_names(&entries), readable);
    }

    #[test]
    fn test_split_readable_texts_property_lossy_twins_never_appear(
        twins in any_lossy_twins(),
    ) {
        let mut tree = files_named(&twins, HIDDEN_CONTENT);
        let shown_twin = format!("{LOSSY_TWIN_STEM}{REPLACEMENT_CHARACTER}");
        let shown_content = SHOWN_TWIN_CONTENT.as_bytes().to_vec();
        let shown_name = shown_twin.clone().into_bytes();
        tree.insert(shown_name, shown_content);
        let copy = commit_raw_tree(&tree)?;
        let reader = copy.open_reader()?;

        let entries = list_root(&reader)?;

        let shown_count =
            entries.iter().filter(|entry| entry.name == shown_twin).count();
        prop_assert_eq!(shown_count, 1, "{:?}", entries);
        prop_assert_eq!(entries.len(), 1, "{:?}", entries);
        let shown_text = read_main_text(&reader, &shown_twin)?;
        prop_assert_eq!(shown_text, SHOWN_TWIN_CONTENT);
    }
}
