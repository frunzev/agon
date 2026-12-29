use proptest::prelude::{Strategy, prop_assert, prop_assert_eq, proptest};
use proptest::sample::select;

use crate::broken_rules::find_broken_rule;
use crate::layout::{MODULES, PARTS_BEFORE_THE_SPLIT};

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
    ) {
        let doors = [
            format!("modules/{module}/api.rs"),
            format!("modules/{module}/features/{feature}/api.rs"),
        ];

        for door in doors {
            let open = find_broken_rule(&door, &format!("pub mod {inner};"));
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
        let import = format!("use agon_{module}::{item};");
        let need = format!("agon-{module} = {{ path = \"../{module}\" }}");

        prop_assert!(find_broken_rule(&code, &import).is_some());
        prop_assert!(find_broken_rule("shared/Cargo.toml", &need).is_some());
    }

    #[test]
    fn test_find_broken_rule_property_a_module_calls_another_by_its_api(
        (own, other) in two_modules(),
        feature in NAME,
        file in NAME,
        inner in select(vec!["features", "shared"]),
    ) {
        let places = [
            format!("modules/{own}/api.rs"),
            format!("modules/{own}/shared/{file}.rs"),
            format!("modules/{own}/features/{feature}/{file}.rs"),
        ];
        let recipe = format!("modules/{own}/Cargo.toml");
        let folder = format!("../../../{other}/{inner}/{file}.rs");
        let past_the_api = [
            format!("use agon_{other}::{inner}::{file};"),
            format!("use agon_{other}::{{{inner}::{file}, {feature}}};"),
            format!("#[path = \"{folder}\"]"),
        ];
        let by_api = format!("use agon_{other}::{{{feature}, {file}}};");
        let need = format!("agon-{other} = {{ path = \"../{other}\" }}");

        for place in &places {
            for line in &past_the_api {
                prop_assert!(find_broken_rule(place, line).is_some());
            }
            prop_assert_eq!(find_broken_rule(place, &by_api), None);
        }
        prop_assert_eq!(find_broken_rule(&recipe, &need), None);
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
    fn test_find_broken_rule_property_a_split_module_needs_no_old_part(
        module in module(),
        part in select(PARTS_BEFORE_THE_SPLIT.to_vec()),
    ) {
        let need =
            format!("orchestration-{part} = {{ path = \"../{part}\" }}");

        let recipe = format!("modules/{module}/Cargo.toml");
        let split = find_broken_rule(&recipe, &need);
        let old = find_broken_rule("server/Cargo.toml", &need);

        prop_assert!(split.is_some());
        prop_assert_eq!(old, None);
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
    }

    #[test]
    fn test_find_broken_rule_property_screens_use_other_modules_by_api(
        (own, other) in two_modules(),
        feature in NAME,
        file in NAME,
    ) {
        let screen = format!("ui/lib/features/{own}/{feature}/{file}.dart");
        let past = format!("import '{PACKAGE}/{other}/{feature}/api.dart';");
        let inner = format!("import '{PACKAGE}/{other}/shared/{file}.dart';");
        let by_api = format!("import '{PACKAGE}/{other}/api.dart';");

        prop_assert!(find_broken_rule(&screen, &past).is_some());
        prop_assert!(find_broken_rule(&screen, &inner).is_some());
        prop_assert_eq!(find_broken_rule(&screen, &by_api), None);
        prop_assert_eq!(find_broken_rule("ui/lib/main.dart", &by_api), None);
        prop_assert!(find_broken_rule("ui/lib/main.dart", &past).is_some());
    }

    #[test]
    fn test_find_broken_rule_property_screens_use_other_features_by_api(
        module in module(),
        (own, other) in two_names(),
        file in NAME,
    ) {
        let screen = format!("ui/lib/features/{module}/{own}/{file}.dart");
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
        let widget = format!("ui/lib/shared/widgets/{file}.dart");
        let import = format!("import '{PACKAGE}/{module}/api.dart';");

        prop_assert!(find_broken_rule(&widget, &import).is_some());
    }
}
