use proptest::collection::btree_set;
use proptest::prelude::{prop_assert, prop_assert_eq, prop_assume, proptest};
use proptest::sample::select;

use crate::broken_rules::find_broken_rule;
use crate::layout::{
    MAIN_WINDOW, MODULES, SCREEN_API, SCREEN_FILES, find_wrong_screen_areas,
    find_wrong_screen_features, find_wrong_screen_files,
};
use crate::shared_files::find_lonely_shared_files;

const NAME: &str = "[a-z]{1,8}_[a-z]{1,8}_part";

fn leave_out<'a>(entries: &[&'a str], missing: &str) -> Vec<&'a str> {
    let mut left = entries.to_vec();
    left.retain(|entry| *entry != missing);
    left
}

fn write_import(target: &str) -> String {
    format!("import '{target}';")
}

fn list_lonely(files: &[(&str, &[&str])]) -> Vec<String> {
    let files: Vec<(String, String)> = files
        .iter()
        .map(|(path, used)| {
            let imports: Vec<String> = used
                .iter()
                .map(|used| format!("package:agent_orchestration/{used}"))
                .map(|used| write_import(&used))
                .collect();
            ((*path).to_owned(), imports.join("\n"))
        })
        .collect();
    find_lonely_shared_files(&files)
        .iter()
        .filter_map(|line| line.split_once(':'))
        .map(|(path, _)| path.to_owned())
        .collect()
}

proptest! {
    #[test]
    fn test_find_broken_rule_property_a_short_path_opens_no_more_than_a_long(
        module in select(MODULES.to_vec()),
        other_module in select(MODULES.to_vec()),
        feature in NAME,
        other in NAME,
        file in NAME,
    ) {
        prop_assume!(module != other_module && feature != other);
        let features = "modules/ui/lib/features";
        let screen = format!("{features}/{module}/{feature}/{file}.dart");
        let door = format!("{features}/{module}/api.dart");
        let forbidden = [
            format!("../../{other_module}/{feature}/{file}.dart"),
            format!("../../{other_module}/{feature}/api.dart"),
            format!("../../{other_module}/shared/{file}.dart"),
            format!("../{other}/{file}.dart"),
        ];
        let allowed = [
            format!("{file}.dart"),
            format!("./{file}.dart"),
            format!("../{other}/api.dart"),
            format!("../shared/{file}.dart"),
            format!("../../{other_module}/api.dart"),
            format!("../../../shared/{file}.dart"),
        ];

        for target in &forbidden {
            let broken = find_broken_rule(&screen, &write_import(target));
            prop_assert!(broken.is_some());
        }
        for target in &allowed {
            let broken = find_broken_rule(&screen, &write_import(target));
            prop_assert_eq!(broken, None);
        }
        let own = write_import(&format!("{feature}/{file}.dart"));
        let foreign =
            write_import(&format!("../{other_module}/{feature}/{file}.dart"));
        prop_assert_eq!(find_broken_rule(&door, &own), None);
        prop_assert!(find_broken_rule(&door, &foreign).is_some());
    }

    #[test]
    fn test_find_broken_rule_property_only_the_main_window_opens_the_app(
        module in select(MODULES.to_vec()),
        feature in NAME,
        file in NAME,
        app_file in select(vec!["app.dart", "main.dart"]),
    ) {
        let lib = "modules/ui/lib";
        let package =
            write_import(&format!("package:agent_orchestration/{app_file}"));
        let short = write_import(&format!("../../../{app_file}"));
        let screen = format!("{lib}/features/{module}/{feature}/{file}.dart");
        let widget = format!("{lib}/shared/{feature}/{file}.dart");
        let window =
            format!("{lib}/features/{MAIN_WINDOW}/{feature}/{file}.dart");
        let main = format!("{lib}/main.dart");

        prop_assert!(find_broken_rule(&screen, &package).is_some());
        prop_assert!(find_broken_rule(&screen, &short).is_some());
        prop_assert!(find_broken_rule(&widget, &package).is_some());
        prop_assert_eq!(find_broken_rule(&window, &package), None);
        prop_assert_eq!(find_broken_rule(&main, &package), None);
    }

    #[test]
    fn test_find_wrong_screen_files_property_only_features_and_shared(
        loose in NAME,
        missing in select(SCREEN_FILES.to_vec()),
    ) {
        let beside = [&SCREEN_FILES[..], &[loose.as_str()]].concat();

        prop_assert_eq!(
            find_wrong_screen_files(&SCREEN_FILES),
            Vec::<String>::new()
        );
        prop_assert_eq!(find_wrong_screen_files(&beside), vec![loose]);
        prop_assert_eq!(
            find_wrong_screen_files(&leave_out(&SCREEN_FILES, missing)),
            vec![format!("no {missing}")]
        );
    }

    #[test]
    fn test_find_wrong_screen_areas_property_each_module_has_its_screens(
        loose in NAME,
        missing in select(MODULES.to_vec()),
    ) {
        let areas = [&MODULES[..], &[MAIN_WINDOW]].concat();
        let beside = [&areas[..], &[loose.as_str()]].concat();

        prop_assert_eq!(find_wrong_screen_areas(&areas), Vec::<String>::new());
        prop_assert_eq!(find_wrong_screen_areas(&beside), vec![loose]);
        prop_assert_eq!(
            find_wrong_screen_areas(&leave_out(&areas, missing)),
            vec![format!("no {missing}")]
        );
    }

    #[test]
    fn test_find_wrong_screen_features_property_names_come_from_the_module(
        features in btree_set("[a-z]{1,8}", 1..6),
        loose in NAME,
    ) {
        let features: Vec<&str> =
            features.iter().map(String::as_str).collect();
        let entries = [&features[..], &[SCREEN_API, "shared"]].concat();
        let beside = [&entries[..], &[loose.as_str()]].concat();

        prop_assert_eq!(
            find_wrong_screen_features(&entries, &features),
            Vec::<String>::new()
        );
        prop_assert_eq!(
            find_wrong_screen_features(&beside, &features),
            vec![loose]
        );
        prop_assert_eq!(
            find_wrong_screen_features(&features, &features),
            vec![format!("no {SCREEN_API}")]
        );
    }
    #[test]
    fn test_find_lonely_shared_files_property_shared_means_two_modules(
        module in select([&MODULES[..], &[MAIN_WINDOW]].concat()),
        other_module in select(MODULES.to_vec()),
        feature in NAME,
        other in NAME,
        file in NAME,
        inner in NAME,
    ) {
        prop_assume!(module != other_module);
        prop_assume!(feature != other && file != inner);
        let outer = format!("shared/{feature}/{file}.dart");
        let needed = format!("shared/{other}/{inner}.dart");
        let user = format!("features/{module}/{feature}/{file}.dart");
        let near = format!("features/{module}/{other}/{file}.dart");
        let far = format!("features/{other_module}/{feature}/{file}.dart");
        let used: &[&str] = &[&outer];
        let shared: [(&str, &[&str]); 2] =
            [(&outer, &[&needed]), (&needed, &[])];
        let with = |second| {
            let users = [(user.as_str(), used), (second, used)];
            [&shared[..], &users].concat()
        };

        prop_assert_eq!(
            list_lonely(&with(&near)),
            vec![outer.clone(), needed.clone()]
        );
        prop_assert_eq!(list_lonely(&with(&far)), Vec::<String>::new());
        prop_assert_eq!(list_lonely(&with("app.dart")), Vec::<String>::new());
    }

    #[test]
    fn test_find_lonely_shared_files_property_module_shared_means_two_features(
        module in select(MODULES.to_vec()),
        other_module in select(MODULES.to_vec()),
        feature in NAME,
        other in NAME,
        file in NAME,
    ) {
        prop_assume!(module != other_module && feature != other);
        let outer = format!("features/{module}/shared/{file}.dart");
        let door = format!("features/{module}/api.dart");
        let user = format!("features/{module}/{feature}/{file}.dart");
        let near = format!("features/{module}/{other}/{file}.dart");
        let far = format!("features/{other_module}/{feature}/{file}.dart");
        let used: &[&str] = &[&outer];
        let one: [(&str, &[&str]); 4] =
            [(&outer, &[]), (&door, used), (&user, used), (&far, &[&door])];
        let two = [&one[..], &[(near.as_str(), used)]].concat();

        prop_assert_eq!(list_lonely(&one), vec![outer.clone()]);
        prop_assert_eq!(list_lonely(&two), Vec::<String>::new());
    }
}
