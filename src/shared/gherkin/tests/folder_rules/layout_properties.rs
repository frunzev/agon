use std::slice::from_ref;

use proptest::collection::btree_set;
use proptest::prelude::{
    Strategy, any, prop_assert, prop_assert_eq, proptest,
};
use proptest::sample::select;

use crate::layout::{
    FEATURE_API, FEATURE_PARTS, MODULES, NEEDED_ENTRIES, OLD_FOLDERS,
    PACKAGE_FILES, PLACES, SCREENS, SHARED_PACKAGES, START_FOLDERS,
    START_PARTS, TEST_FOLDER, find_wrong_entries, find_wrong_feature_entries,
    find_wrong_modules, find_wrong_places, find_wrong_shared_entries,
    find_wrong_start_folders, find_wrong_start_parts, is_extra_test_folder,
};

const NAME: &str = "[a-z]{1,8}_[a-z]{1,8}";

fn unknown_name() -> impl Strategy<Value = String> {
    NAME.prop_filter("no old folder", |name| {
        !OLD_FOLDERS.contains(&name.as_str())
    })
}

fn leave_out<'a>(entries: &[&'a str], missing: &str) -> Vec<&'a str> {
    entries
        .iter()
        .copied()
        .filter(|entry| *entry != missing)
        .collect()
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
        missing in 0..3_usize,
        doubled in select(FEATURE_PARTS.to_vec()),
        loose in NAME,
    ) {
        let ending = if in_folders { "" } else { ".rs" };
        let needed = [
            FEATURE_API.to_owned(),
            format!("{feature}.feature"),
            TEST_FOLDER.to_owned(),
        ];
        let mut entries = needed.to_vec();
        entries.extend(parts.iter().map(|part| format!("{part}{ending}")));
        let find_wrong = |entries: &[String]| {
            let names: Vec<&str> =
                entries.iter().map(String::as_str).collect();
            find_wrong_feature_entries(&feature, &names)
        };

        prop_assert_eq!(find_wrong(&entries), Vec::<String>::new());
        let mut too_few = entries.clone();
        let left_out = too_few.remove(missing);
        prop_assert_eq!(find_wrong(&too_few), vec![format!("no {left_out}")]);

        let loose_file = format!("{loose}.rs");
        let other_requirement = format!("{feature}{loose}.feature");
        for wrong in [loose, loose_file, other_requirement] {
            let too_many = [&entries[..], from_ref(&wrong)].concat();
            prop_assert_eq!(find_wrong(&too_many), vec![wrong]);
        }

        let doubled_part = [format!("{doubled}.rs"), doubled.to_owned()];
        let both = [&needed[..], &doubled_part].concat();
        prop_assert_eq!(
            find_wrong(&both),
            vec![format!("{doubled}.rs beside {doubled}/")]
        );
    }

    #[test]
    fn test_is_extra_test_folder_property_only_modules_and_features_have_one(
        module in select(MODULES.to_vec()),
        feature in NAME,
        inner in NAME,
    ) {
        let known = [
            format!("modules/{module}"),
            format!("modules/{module}/features/{feature}"),
        ];
        let others = [
            format!("modules/{module}/shared"),
            format!("modules/{module}/shared/{inner}"),
            format!("modules/{module}/shared/device/{inner}"),
            format!("modules/{module}/features/{feature}/device"),
            format!("modules/{module}/features/{feature}/rules/{inner}"),
        ];

        for place in &known {
            let folder = format!("{place}/{TEST_FOLDER}");
            prop_assert!(!is_extra_test_folder(&folder));
        }
        for place in &others {
            let folder = format!("{place}/{TEST_FOLDER}");
            prop_assert!(is_extra_test_folder(&folder));
            prop_assert!(!is_extra_test_folder(place));
        }
    }

    #[test]
    fn test_find_wrong_places_property_sources_have_exactly_three_places(
        missing in select(PLACES.to_vec()),
        module in select(MODULES.to_vec()),
        old in select(OLD_FOLDERS.to_vec()),
        unknown in unknown_name(),
    ) {
        let beside = [&PLACES[..], &[module, old, &unknown]].concat();

        prop_assert_eq!(find_wrong_places(&PLACES), Vec::<String>::new());
        prop_assert_eq!(
            find_wrong_places(&beside),
            vec![module.to_owned(), old.to_owned(), unknown.clone()]
        );
        prop_assert_eq!(
            find_wrong_places(&leave_out(&PLACES, missing)),
            vec![format!("no {missing}")]
        );
    }

    #[test]
    fn test_find_wrong_modules_property_the_package_holds_exactly_its_modules(
        missing in select(MODULES.to_vec()),
        old in select(OLD_FOLDERS.to_vec()).prop_filter(
            "no screens",
            |old| *old != SCREENS,
        ),
        unknown in unknown_name(),
    ) {
        let entries = [&PACKAGE_FILES[..], &MODULES, &[SCREENS]].concat();
        let beside = [&entries[..], &[old, &unknown]].concat();

        prop_assert_eq!(find_wrong_modules(&entries), Vec::<String>::new());
        prop_assert_eq!(
            find_wrong_modules(&beside),
            vec![old.to_owned(), unknown.clone()]
        );
        for missing in [missing, SCREENS] {
            prop_assert_eq!(
                find_wrong_modules(&leave_out(&entries, missing)),
                vec![format!("no {missing}")]
            );
        }
    }

    #[test]
    fn test_find_wrong_start_parts_property_only_two_programs_start(
        missing in select(START_PARTS.to_vec()),
        module in select(MODULES.to_vec()),
        unknown in unknown_name(),
    ) {
        let beside = [&START_PARTS[..], &[module, &unknown]].concat();

        prop_assert_eq!(
            find_wrong_start_parts(&START_PARTS),
            Vec::<String>::new()
        );
        prop_assert_eq!(
            find_wrong_start_parts(&beside),
            vec![module.to_owned(), unknown.clone()]
        );
        prop_assert_eq!(
            find_wrong_start_parts(&leave_out(&START_PARTS, missing)),
            vec![format!("no {missing}")]
        );
    }

    #[test]
    fn test_find_wrong_start_folders_property_a_program_has_no_extra_folder(
        part in select(START_PARTS.to_vec()),
        module in select(MODULES.to_vec()),
        place in select(PLACES.to_vec()),
        unknown in unknown_name(),
    ) {
        let (own, foreign): (Vec<_>, Vec<_>) =
            START_FOLDERS.iter().partition(|(owner, _)| *owner == part);
        let own: Vec<&str> = own.iter().map(|(_, folder)| *folder).collect();
        let mut extra: Vec<&str> = foreign
            .iter()
            .map(|(_, folder)| *folder)
            .filter(|folder| !own.contains(folder))
            .collect();
        extra.extend([module, place, &unknown]);
        let beside = [&own[..], &extra].concat();

        prop_assert_eq!(
            find_wrong_start_folders(part, &own),
            Vec::<String>::new()
        );
        prop_assert_eq!(find_wrong_start_folders(part, &beside), extra);
    }

    #[test]
    fn test_find_wrong_shared_entries_property_no_module_or_old_folder_hides(
        missing in select(SHARED_PACKAGES.to_vec()),
        module in select(MODULES.to_vec()),
        place in select(PLACES.to_vec()),
        old in select(OLD_FOLDERS.to_vec()).prop_filter(
            "no shared package",
            |old| !SHARED_PACKAGES.contains(old),
        ),
        basic in unknown_name(),
    ) {
        let entries = [&SHARED_PACKAGES[..], &[&basic]].concat();
        let beside = [&entries[..], &[module, place, old]].concat();

        prop_assert_eq!(
            find_wrong_shared_entries(&entries),
            Vec::<String>::new()
        );
        prop_assert_eq!(
            find_wrong_shared_entries(&beside),
            vec![module.to_owned(), place.to_owned(), old.to_owned()]
        );
        prop_assert_eq!(
            find_wrong_shared_entries(&leave_out(&entries, missing)),
            vec![format!("no {missing}")]
        );
    }
}
