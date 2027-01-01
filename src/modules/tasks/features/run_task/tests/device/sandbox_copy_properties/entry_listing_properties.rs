use agon_modules::tasks::{
    ChangedEntry, TreeEntry, is_object_name, read_changed_entries,
    read_tree_entries,
};
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::select;

const MOST_ENTRIES: usize = 6;
const MODES: [&str; 5] = ["100644", "100755", "120000", "160000", "000000"];

fn mode_strategy() -> impl Strategy<Value = String> {
    select(&MODES[..]).prop_map(str::to_owned)
}

fn object_strategy() -> impl Strategy<Value = String> {
    "([0-9a-f]{40}|[0-9a-f]{64})"
}

fn path_strategy() -> impl Strategy<Value = String> {
    "[^\0]{1,24}"
}

fn changed_entry_strategy() -> impl Strategy<Value = ChangedEntry> {
    let modes = [mode_strategy(), mode_strategy()];
    let objects = [object_strategy(), object_strategy()];
    (path_strategy(), modes, objects).prop_map(
        |(path, [old_mode, new_mode], [old_object, new_object])| {
            ChangedEntry {
                path,
                old_mode,
                old_object,
                new_mode,
                new_object,
            }
        },
    )
}

fn tree_entry_strategy() -> impl Strategy<Value = TreeEntry> {
    (path_strategy(), mode_strategy(), object_strategy())
        .prop_map(|(path, mode, object)| TreeEntry { path, mode, object })
}

fn list_changed(entries: &[ChangedEntry]) -> String {
    let mut records = Vec::new();
    for entry in entries {
        let modes = format!(":{} {}", entry.old_mode, entry.new_mode);
        let objects = format!("{} {}", entry.old_object, entry.new_object);
        records.push(format!("{modes} {objects} M\0{}\0", entry.path));
    }
    records.concat()
}

fn list_tree(entries: &[TreeEntry]) -> String {
    let mut records = Vec::new();
    for entry in entries {
        let TreeEntry { path, mode, object } = entry;
        records.push(format!("{mode} blob {object}\t{path}\0"));
    }
    records.concat()
}

proptest! {
    #[test]
    fn test_read_changed_entries_property_every_name_comes_back(
        entries in vec(changed_entry_strategy(), 0..MOST_ENTRIES),
    ) {
        let listing = list_changed(&entries);

        prop_assert_eq!(read_changed_entries(&listing), entries);
    }

    #[test]
    fn test_read_tree_entries_property_every_name_comes_back(
        entries in vec(tree_entry_strategy(), 0..MOST_ENTRIES),
    ) {
        let listing = list_tree(&entries);

        prop_assert_eq!(read_tree_entries(&listing), entries);
    }

    #[test]
    fn test_is_object_name_property_only_whole_names_count(
        object in object_strategy(),
        place in 0_usize..40,
        stranger in "[^0-9a-f]",
    ) {
        let mut damaged = object.clone();
        damaged.replace_range(place..=place, &stranger);

        prop_assert!(is_object_name(&object));
        prop_assert!(!is_object_name(&damaged));
        prop_assert!(!is_object_name(&object[1..]));
    }
}
