use std::collections::{BTreeMap, BTreeSet};

use orchestration_core::repository_files::{
    RepositoryEntry, RepositoryEntryKind,
};
use orchestration_core::repository_paths::normalize_file_path;
use proptest::prelude::*;

use crate::protection_and_paths_properties::repository_copies::{
    FileTree, REPOSITORY_CASES, create_repository, list_main_folder,
};

const GITLINK_MODE: &str = "160000";

fn any_hostile_name() -> impl Strategy<Value = String> {
    prop_oneof![
        "[a-z]{1,4}\t[a-z]{0,4}",
        "[a-z]{1,4}\n[a-z]{1,4}",
        "-{1,2}[a-z]{1,6}",
        "[a-z]{1,3}[\"'\\\\ #:;=@{}]{1,3}[a-z]{0,3}",
        "[é中😀ü]{1,4}",
        "[a-z]{1,3}  [a-z]{1,3}",
        "[0-9]{1,6}",
    ]
}

fn byte_count(bytes: &[u8]) -> Option<u64> {
    u64::try_from(bytes.len()).ok()
}

fn names_of(entries: &[RepositoryEntry]) -> BTreeSet<String> {
    entries.iter().map(|entry| entry.name.clone()).collect()
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(REPOSITORY_CASES))]

    #[test]
    fn test_parse_tree_record_property_hostile_names_come_back_exactly(
        names in proptest::collection::btree_set(any_hostile_name(), 1..5),
        content in "[a-z]{0,10}",
    ) {
        let lower_names: BTreeSet<String> =
            names.iter().map(|name| name.to_lowercase()).collect();
        prop_assume!(lower_names.len() == names.len());
        let copy = create_repository()?;
        let files: FileTree = names
            .iter()
            .map(|name| (name.clone(), content.clone().into_bytes()))
            .collect();
        copy.commit_tree(&files)?;

        let entries = list_main_folder(&copy.open_reader()?, "")?;

        let readable_names: BTreeSet<String> = names
            .into_iter()
            .filter(|name| normalize_file_path(name).as_ref() == Ok(name))
            .collect();
        prop_assert_eq!(names_of(&entries), readable_names);
        for entry in &entries {
            prop_assert_eq!(entry.kind, RepositoryEntryKind::File);
            prop_assert_eq!(entry.size, byte_count(content.as_bytes()));
        }
    }

    #[test]
    fn test_parse_tree_record_property_links_and_gitlinks_keep_the_listing(
        target in "[a-z./é]{1,30}",
        link_name in "[a-z]{1,6}",
        gitlink_name in "[a-z]{1,6}",
        file_name in "[a-z]{1,6}",
    ) {
        let distinct: BTreeSet<&String> =
            [&target, &link_name, &gitlink_name, &file_name]
                .into_iter()
                .collect();
        prop_assume!(distinct.len() == 4);
        let copy = create_repository()?;
        let files = BTreeMap::from([(file_name.clone(), b"text".to_vec())]);
        copy.add_link(&link_name, &target)?;
        let commit = copy.commit_tree(&files)?;
        let gitlink = format!("{GITLINK_MODE},{commit},{gitlink_name}");
        copy.git(&["update-index", "--add", "--cacheinfo", &gitlink])?;
        copy.git(&["commit", "--message", "Add a gitlink"])?;

        let entries = list_main_folder(&copy.open_reader()?, "")?;

        let by_name: BTreeMap<String, (RepositoryEntryKind, Option<u64>)> =
            entries
                .into_iter()
                .map(|entry| (entry.name, (entry.kind, entry.size)))
                .collect();
        let link_size = byte_count(target.as_bytes());
        prop_assert_eq!(
            by_name.get(&link_name),
            Some(&(RepositoryEntryKind::Link, link_size))
        );
        prop_assert_eq!(
            by_name.get(&file_name),
            Some(&(RepositoryEntryKind::File, Some(4)))
        );
        prop_assert!(by_name.len() <= 3);
    }
}
