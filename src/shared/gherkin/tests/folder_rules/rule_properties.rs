use proptest::prelude::{Strategy, prop_assert, prop_assert_eq, proptest};
use proptest::sample::select;

use crate::broken_rules::find_broken_rule;
use crate::layout::MODULES;

const NAME: &str = "[a-z]{1,8}_[a-z]{1,8}";
const PACKAGE: &str = "package:agent_orchestration/features";

fn module() -> impl Strategy<Value = &'static str> {
    select(MODULES.to_vec())
}

fn two_names() -> impl Strategy<Value = (String, String)> {
    (NAME, NAME).prop_filter("two names", |(one, other)| one != other)
}

fn two_modules() -> impl Strategy<Value = (&'static str, &'static str)> {
    (module(), module()).prop_filter("two modules", |(a, b)| a != b)
}

proptest! {
    #[test]
    fn test_find_broken_rule_property_an_api_opens_no_inner_folder(
        module in module(),
        feature in NAME,
        inner in NAME,
        reach in select(vec!["pub", "pub(crate)", "pub(super)"]),
    ) {
        let doors = [
            format!("modules/{module}/api.rs"),
            format!("modules/{module}/features/{feature}/api.rs"),
        ];

        for door in doors {
            let open = find_broken_rule(&door, &format!("{reach} mod {inner};"));
            let closed = find_broken_rule(&door, &format!("mod {inner};"));
            prop_assert!(open.is_some());
            prop_assert_eq!(closed, None);
        }
    }

    #[test]
    fn test_find_broken_rule_property_what_all_share_knows_no_module(
        module in module(),
        group in NAME,
        item in NAME,
    ) {
        let code = format!("shared/{group}/{item}.rs");
        let import = format!("use agon_modules::{module}::{item};");
        let need = "agon-modules = { path = \"../modules\" }";

        prop_assert!(find_broken_rule(&code, &import).is_some());
        prop_assert!(find_broken_rule("shared/Cargo.toml", need).is_some());
    }

    #[test]
    fn test_find_broken_rule_property_a_module_calls_any_other_by_its_api(
        (own, other) in two_modules(),
        (feature, file) in two_names(),
        inner in select(vec!["features", "shared"]),
    ) {
        let places = [
            format!("modules/{own}/api.rs"),
            format!("modules/{own}/shared/{file}.rs"),
            format!("modules/{own}/features/{feature}/{file}.rs"),
        ];
        let by_api = format!("use crate::{other}::{{{feature}, {file}}};");
        let folder = format!("../../../{other}/{inner}/{file}.rs");
        let past_the_api = [
            format!("#[path = \"{folder}\"]"),
            format!("use crate::{other}::{inner}::{file};"),
        ];
        let own_part = format!("use crate::{own}::shared::{file};");

        for place in &places {
            prop_assert_eq!(find_broken_rule(place, &by_api), None);
            prop_assert_eq!(find_broken_rule(place, &own_part), None);
            for line in &past_the_api {
                prop_assert!(find_broken_rule(place, line).is_some());
            }
        }
    }

    #[test]
    fn test_find_broken_rule_property_a_feature_imports_no_other_feature(
        module in module(),
        (own, other) in two_names(),
        file in NAME,
    ) {
        let code = format!("modules/{module}/features/{own}/{file}.rs");
        let door = format!("modules/{module}/features/{own}/api.rs");
        let import = |feature: &str| {
            format!("use crate::features::{feature}::list_all;")
        };
        let longer = format!("{own}{other}");
        let forbidden = [
            import(&other),
            import(&longer),
            format!("use crate::features::{{{own}, {other}}};"),
            format!("use super::super::{other}::list_all;"),
        ];

        for line in forbidden {
            prop_assert!(find_broken_rule(&code, &line).is_some());
        }
        let climbing = format!("use super::{other}::list_all;");
        prop_assert!(find_broken_rule(&door, &climbing).is_some());
        prop_assert_eq!(find_broken_rule(&code, &import(&own)), None);
        prop_assert_eq!(find_broken_rule(&code, "use super::requests;"), None);
        let shared = "use crate::shared::Workspace;";
        prop_assert_eq!(find_broken_rule(&code, shared), None);
    }

    #[test]
    fn test_find_broken_rule_property_no_module_lies_inside_of_a_module(
        module in module(),
        (feature, folder) in two_names(),
        inner in select(vec!["features", "shared"]),
        file in NAME,
    ) {
        let places = [
            format!("modules/{module}/shared"),
            format!("modules/{module}/features/{feature}"),
        ];

        for place in &places {
            let part = format!("{place}/{folder}/{file}.rs");
            let deeper = [
                format!("{place}/{folder}/api.rs"),
                format!("{place}/{inner}/{file}.rs"),
                format!("{place}/{folder}/{inner}/{file}.rs"),
            ];

            prop_assert_eq!(find_broken_rule(&part, ""), None);
            for path in &deeper {
                prop_assert!(find_broken_rule(path, "").is_some());
            }
        }
    }

    #[test]
    fn test_find_broken_rule_property_the_list_of_modules_only_lists_them(
        module in module(),
        name in NAME,
    ) {
        let list = "modules/lib.rs";
        let listed = format!(
            "#[path = \"{module}/api.rs\"]\npub mod {module};\n"
        );
        let others = [
            format!("pub mod {name};"),
            format!("#[path = \"../{name}/lib.rs\"]"),
            format!("pub use {module}::{name};"),
        ];

        prop_assert_eq!(find_broken_rule(list, &listed), None);
        for line in &others {
            let text = format!("{listed}{line}");
            prop_assert!(find_broken_rule(list, &text).is_some());
        }
    }

    #[test]
    fn test_find_broken_rule_property_shared_code_knows_no_feature(
        module in module(),
        feature in NAME,
        file in NAME,
    ) {
        let import = format!("use crate::features::{feature}::list_all;");

        let inner = format!("modules/{module}/shared/{file}.rs");
        let shared = find_broken_rule(&inner, &import);
        let api = format!("modules/{module}/api.rs");
        let door = find_broken_rule(&api, &import);

        prop_assert!(shared.is_some());
        prop_assert_eq!(door, None);
    }

    #[test]
    fn test_find_broken_rule_property_no_file_lies_beside_the_features(
        module in module(),
        name in NAME,
    ) {
        let beside = format!("modules/{module}/features/{name}.rs");
        let inside = format!("modules/{module}/features/{name}/{name}.rs");
        let list = format!("modules/{module}/features/mod.rs");

        prop_assert!(find_broken_rule(&beside, "").is_some());
        prop_assert_eq!(find_broken_rule(&inside, ""), None);
        prop_assert_eq!(find_broken_rule(&list, ""), None);

        let listed = format!("#[path = \"{name}/api.rs\"]\npub mod {name};\n");
        let more = format!("{listed}pub use {name}::list_all;");
        prop_assert_eq!(find_broken_rule(&list, &listed), None);
        prop_assert!(find_broken_rule(&list, &more).is_some());
    }

    #[test]
    fn test_find_broken_rule_property_no_guide_lies_beside_the_code(
        module in module(),
        folder in NAME,
        name in "[A-Z]{1,8}",
    ) {
        let places = [
            format!("modules/{module}"),
            format!("modules/{module}/shared/{folder}"),
            format!("modules/ui/lib/features/{module}"),
            format!("shared/{folder}"),
            "start/device".to_owned(),
        ];

        for place in places {
            let guide = format!("{place}/{name}.md");
            prop_assert!(find_broken_rule(&guide, "").is_some());
        }
        let platform = format!("modules/ui/ios/{folder}/{name}.md");
        prop_assert_eq!(find_broken_rule(&platform, ""), None);
    }

    #[test]
    fn test_find_broken_rule_property_screens_use_other_modules_by_api(
        (own, other) in two_modules(),
        feature in NAME,
        file in NAME,
    ) {
        let screen =
            format!("modules/ui/lib/features/{own}/{feature}/{file}.dart");
        let main = "modules/ui/lib/main.dart";
        let past = format!("import '{PACKAGE}/{other}/{feature}/api.dart';");
        let inner = format!("import '{PACKAGE}/{other}/shared/{file}.dart';");
        let by_api = format!("import '{PACKAGE}/{other}/api.dart';");
        let words = format!("'see src/modules/{other}/features/{feature}'");

        prop_assert_eq!(find_broken_rule(&screen, &words), None);
        prop_assert!(find_broken_rule(&screen, &past).is_some());
        prop_assert!(find_broken_rule(&screen, &inner).is_some());
        prop_assert_eq!(find_broken_rule(&screen, &by_api), None);
        prop_assert_eq!(find_broken_rule(main, &by_api), None);
        prop_assert!(find_broken_rule(main, &past).is_some());
    }

    #[test]
    fn test_find_broken_rule_property_screens_use_other_features_by_api(
        module in module(),
        (own, other) in two_names(),
        file in NAME,
    ) {
        let screen =
            format!("modules/ui/lib/features/{module}/{own}/{file}.dart");
        let import = |feature: &str, name: &str| {
            format!("import '{PACKAGE}/{module}/{feature}/{name}.dart';")
        };

        let past = find_broken_rule(&screen, &import(&other, &file));
        let by_api = find_broken_rule(&screen, &import(&other, "api"));
        let same = find_broken_rule(&screen, &import(&own, &file));
        let shared = find_broken_rule(&screen, &import("shared", &file));

        prop_assert!(past.is_some());
        prop_assert_eq!(by_api, None);
        prop_assert_eq!(same, None);
        prop_assert_eq!(shared, None);
    }

    #[test]
    fn test_find_broken_rule_property_shared_widgets_know_no_feature(
        module in module(),
        file in NAME,
    ) {
        let widget = format!("modules/ui/lib/shared/widgets/{file}.dart");
        let import = format!("import '{PACKAGE}/{module}/api.dart';");

        prop_assert!(find_broken_rule(&widget, &import).is_some());
    }
}
