use agon_modules::tasks::{
    ChangedEntry, FolderChanges, FolderPair, TreeEntry, is_object_name,
    read_folder_changes, read_tree_entries,
};
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::select;

const MOST_ENTRIES: usize = 6;
const MODES: [&str; 5] = ["100644", "100755", "120000", "160000", "000000"];
const FOLDER_MODE: &str = "040000";
const NOTHING_MODE: &str = "000000";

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

fn folder_strategy() -> impl Strategy<Value = (FolderPair, Vec<ChangedEntry>)>
{
    let trees = [object_strategy(), object_strategy()];
    let entries = vec(changed_entry_strategy(), 0..MOST_ENTRIES);
    ("([a-z]{1,5}/){0,3}", trees, entries).prop_map(
        |(path, [old_tree, new_tree], entries)| {
            let pair = FolderPair {
                path,
                old_tree,
                new_tree,
            };
            (pair, entries)
        },
    )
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
    fn test_read_folder_changes_property_every_file_keeps_its_folder(
        folders in vec(folder_strategy(), 0..MOST_ENTRIES),
    ) {
        let mut listing = String::new();
        let mut pairs = Vec::new();
        let mut expected = Vec::new();
        for (pair, entries) in folders {
            let FolderPair { old_tree, new_tree, .. } = &pair;
            listing.extend([old_tree, " ", new_tree, "\n"]);
            listing.push_str(&list_changed(&entries));
            for entry in entries {
                let path = format!("{}{}", pair.path, entry.path);
                if [&entry.old_mode, &entry.old_object]
                    != [&entry.new_mode, &entry.new_object]
                {
                    expected.push(ChangedEntry { path, ..entry });
                }
            }
            pairs.push(pair);
        }

        let changes = read_folder_changes(&listing, &pairs, &"e".repeat(40));

        prop_assert_eq!(changes, Some(FolderChanges {
            entries: expected,
            folders: Vec::new(),
        }));
    }

    #[test]
    fn test_read_folder_changes_property_a_folder_is_looked_into_later(
        parent in "([a-z]{1,5}/){0,3}",
        name in "[^\0/]{1,12}",
        mode in mode_strategy(),
        [object, tree] in ["[0-9a-f]{40}", "[0-9a-f]{40}"],
        was_folder in any::<bool>(),
    ) {
        let empty_tree = "e".repeat(40);
        let nothing = "0".repeat(40);
        let mut entry = ChangedEntry {
            path: name.clone(),
            old_mode: FOLDER_MODE.to_owned(),
            old_object: tree.clone(),
            new_mode: mode.clone(),
            new_object: object.clone(),
        };
        let mut trees = [tree, empty_tree.clone()];
        let mut sides = [[NOTHING_MODE, &nothing], [&mode, &object]];
        if !was_folder {
            entry = ChangedEntry {
                old_mode: entry.new_mode,
                old_object: entry.new_object,
                new_mode: entry.old_mode,
                new_object: entry.old_object,
                ..entry
            };
            trees.reverse();
            sides.reverse();
        }
        let pair = FolderPair {
            path: parent.clone(),
            old_tree: nothing.clone(),
            new_tree: nothing.clone(),
        };
        let listing = format!("trees\n{}", list_changed(&[entry]));

        let changes = read_folder_changes(&listing, &[pair], &empty_tree);

        let path = format!("{parent}{name}");
        let [[old_mode, old_object], [new_mode, new_object]] = sides;
        let file = ChangedEntry {
            path: path.clone(),
            old_mode: old_mode.to_owned(),
            old_object: old_object.to_owned(),
            new_mode: new_mode.to_owned(),
            new_object: new_object.to_owned(),
        };
        let [old_tree, new_tree] = trees;
        let is_file = sides[0] != sides[1];
        prop_assert_eq!(changes, Some(FolderChanges {
            entries: if is_file { vec![file] } else { Vec::new() },
            folders: vec![FolderPair {
                path: format!("{path}/"),
                old_tree,
                new_tree,
            }],
        }));
    }

    #[test]
    fn test_read_folder_changes_property_a_cut_answer_is_no_answer(
        folders in vec(folder_strategy(), 1..MOST_ENTRIES),
        cut in any::<prop::sample::Index>(),
    ) {
        let mut listing = String::new();
        let mut pairs = Vec::new();
        let mut last_folder = 0;
        for (pair, entries) in folders {
            last_folder = listing.len();
            listing.push_str("trees\n");
            listing.push_str(&list_changed(&entries));
            pairs.push(pair);
        }
        let cut = last_folder + cut.index("trees".len());
        let listing = &listing[..cut];

        let changes = read_folder_changes(listing, &pairs, &"e".repeat(40));

        prop_assert_eq!(changes, None);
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
