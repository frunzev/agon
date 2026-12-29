use std::slice::from_ref;

use proptest::collection::btree_set;
use proptest::prelude::{Strategy, any, prop_assert_eq, proptest};
use proptest::sample::select;

use crate::layout::{
    FEATURE_API, FEATURE_PARTS, MODULES, NEEDED_ENTRIES, PACKAGE_FILES,
    PARTS_BEFORE_THE_SPLIT, TEST_FOLDER, find_wrong_entries,
    find_wrong_feature_entries, find_wrong_modules, find_wrong_places,
};

const NAME: &str = "[a-z]{1,8}_[a-z]{1,8}";

fn other_name() -> impl Strategy<Value = String> {
    NAME.prop_filter("no known part", |name| {
        !PARTS_BEFORE_THE_SPLIT.contains(&name.as_str())
    })
}

proptest! {
    #[test]
    fn test_find_wrong_entries_property_a_module_has_exactly_its_parts(
        has_tests in any::<bool>(),
        missing in select(NEEDED_ENTRIES.to_vec()),
        loose in NAME,
    ) {
        let tests: &[&str] = if has_tests { &[TEST_FOLDER] } else { &[] };
        let entries = [&NEEDED_ENTRIES[..], tests].concat();
        let too_many = [&entries[..], &[loose.as_str()]].concat();
        let too_few: Vec<&str> = entries
            .iter()
            .copied()
            .filter(|entry| *entry != missing)
            .collect();

        prop_assert_eq!(find_wrong_entries(&entries), Vec::<String>::new());
        prop_assert_eq!(find_wrong_entries(&too_many), vec![loose]);
        prop_assert_eq!(
            find_wrong_entries(&too_few),
            vec![format!("no {missing}")]
        );
    }

    #[test]
    fn test_find_wrong_feature_entries_property_a_part_is_a_file_or_a_folder(
        feature in NAME,
        parts in btree_set(select(FEATURE_PARTS.to_vec()), 0..=3),
        in_folders in any::<bool>(),
        has_tests in any::<bool>(),
        has_requirement in any::<bool>(),
        doubled in select(FEATURE_PARTS.to_vec()),
        loose in NAME,
    ) {
        let ending = if in_folders { "" } else { ".rs" };
        let mut entries = vec![FEATURE_API.to_owned()];
        entries.extend(parts.iter().map(|part| format!("{part}{ending}")));
        if has_tests {
            entries.push(TEST_FOLDER.to_owned());
        }
        if has_requirement {
            entries.push(format!("{feature}.feature"));
        }
        let find_wrong = |entries: &[String]| {
            let names: Vec<&str> =
                entries.iter().map(String::as_str).collect();
            find_wrong_feature_entries(&feature, &names)
        };

        prop_assert_eq!(find_wrong(&entries), Vec::<String>::new());
        prop_assert_eq!(
            find_wrong(&entries[1..]),
            vec![format!("no {FEATURE_API}")]
        );

        let loose_file = format!("{loose}.rs");
        let other_requirement = format!("{feature}{loose}.feature");
        for wrong in [loose, loose_file, other_requirement] {
            let too_many = [&entries[..], from_ref(&wrong)].concat();
            prop_assert_eq!(find_wrong(&too_many), vec![wrong]);
        }

        let both = [
            FEATURE_API.to_owned(),
            format!("{doubled}.rs"),
            doubled.to_owned(),
        ];
        prop_assert_eq!(
            find_wrong(&both),
            vec![format!("{doubled}.rs beside {doubled}/")]
        );
    }

    #[test]
    fn test_find_wrong_places_property_a_module_lies_only_in_modules(
        module in select(MODULES.to_vec()),
        old in select(PARTS_BEFORE_THE_SPLIT.to_vec()),
        unknown in other_name(),
    ) {
        let places = ["modules", "shared", "start", old];
        let beside = [&places[..], &[module, &unknown]].concat();

        prop_assert_eq!(find_wrong_places(&places), Vec::<String>::new());
        prop_assert_eq!(
            find_wrong_places(&beside),
            vec![module.to_owned(), unknown.clone()]
        );
        let modules = [&PACKAGE_FILES[..], &[module]].concat();
        prop_assert_eq!(find_wrong_modules(&modules), Vec::<String>::new());
        prop_assert_eq!(
            find_wrong_modules(&[module, old, &unknown]),
            vec![old.to_owned(), unknown]
        );
    }
}
