use agon_modules::tasks::{
    ChangedEntry, EntryFacts, EntryRefusal, find_refusal, stays_in_project,
};
use proptest::prelude::*;
use proptest::sample::select;

const FILE_MODES: [&str; 2] = ["100644", "100755"];
const LINK_MODE: &str = "120000";
const REPOSITORY_MODE: &str = "160000";
const NOTHING_MODE: &str = "000000";
const LINK_PATH: &str = "docs/link";

fn change_to(new_mode: &str) -> ChangedEntry {
    ChangedEntry {
        path: LINK_PATH.to_owned(),
        old_mode: FILE_MODES[0].to_owned(),
        old_object: "1".repeat(40),
        new_mode: new_mode.to_owned(),
        new_object: "2".repeat(40),
    }
}

fn mode_strategy() -> impl Strategy<Value = String> {
    prop_oneof![
        select(&FILE_MODES[..]).prop_map(str::to_owned),
        Just(LINK_MODE.to_owned()),
        Just(REPOSITORY_MODE.to_owned()),
        Just(NOTHING_MODE.to_owned()),
        "[0-7]{6}",
    ]
}

proptest! {
    #[test]
    fn test_find_refusal_property_a_hidden_file_here_stays_as_it_is(
        new_mode in mode_strategy(),
        belongs_to_the_person in any::<bool>(),
        has_known_contents in any::<bool>(),
        target in prop::option::of("[a-z./]{0,12}"),
    ) {
        let entry = change_to(&new_mode);
        let facts = EntryFacts {
            is_hidden: true,
            belongs_to_the_person,
            has_known_contents,
            link_target: target.as_deref(),
        };

        let refusal = find_refusal(&entry, facts);

        if belongs_to_the_person || entry.is_deletion() {
            prop_assert_eq!(refusal, Some(EntryRefusal::HiddenFile));
        }
    }

    #[test]
    fn test_find_refusal_property_only_files_and_inner_links_get_out(
        new_mode in mode_strategy(),
        belongs_to_the_person in any::<bool>(),
        has_known_contents in any::<bool>(),
        target in prop::option::of("[a-z./]{0,12}"),
    ) {
        let entry = change_to(&new_mode);
        let facts = EntryFacts {
            is_hidden: false,
            belongs_to_the_person,
            has_known_contents,
            link_target: target.as_deref(),
        };
        let is_inner_link = new_mode == LINK_MODE
            && target
                .as_deref()
                .is_some_and(|target| stays_in_project(LINK_PATH, target));
        let is_file = FILE_MODES.contains(&new_mode.as_str());
        let may_get_out = new_mode == NOTHING_MODE
            || (has_known_contents && (is_inner_link || is_file));

        let refusal = find_refusal(&entry, facts);

        prop_assert_eq!(refusal.is_none(), may_get_out, "{:?}", refusal);
    }
}
