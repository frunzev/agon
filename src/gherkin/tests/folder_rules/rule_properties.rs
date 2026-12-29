use proptest::prelude::{Strategy, prop_assert, prop_assert_eq, proptest};
use proptest::sample::select;

use super::{BASE_MODULES, TOP_MODULES, find_broken_rule};

const NAME: &str = "[a-z]{1,8}_[a-z]{1,8}";
const PACKAGE: &str = "package:agent_orchestration";

fn two_features() -> impl Strategy<Value = (String, String)> {
    (NAME, NAME)
        .prop_filter("two different features", |(one, other)| one != other)
}

proptest! {
    #[test]
    fn test_find_broken_rule_property_shared_code_knows_no_feature(
        module in select(TOP_MODULES.to_vec()),
        file in NAME,
        feature in NAME,
    ) {
        let rust = format!("use crate::features::{feature}::list_all;");
        let dart = format!("import '{PACKAGE}/features/{feature}.dart';");
        let rust_file = format!("{module}/shared/{file}.rs");
        let dart_file = format!("ui/lib/shared/{file}.dart");

        prop_assert!(find_broken_rule(&rust_file, &rust).is_some());
        prop_assert!(find_broken_rule(&dart_file, &dart).is_some());
        prop_assert_eq!(
            find_broken_rule(&format!("{module}/{file}.rs"), &rust),
            None
        );
    }

    #[test]
    fn test_find_broken_rule_property_only_its_own_feature_sees_a_file(
        (feature, other) in two_features(),
        file in NAME,
    ) {
        let inner =
            format!("import '{PACKAGE}/features/{feature}/{file}.dart';");
        let public = format!("import '{PACKAGE}/features/{feature}.dart';");
        let own = format!("ui/lib/features/{feature}/a.dart");
        let public_file = format!("ui/lib/features/{feature}.dart");
        let foreign = format!("ui/lib/features/{other}/a.dart");
        let outside = format!("ui/lib/{other}.dart");

        prop_assert_eq!(find_broken_rule(&own, &inner), None);
        prop_assert_eq!(find_broken_rule(&public_file, &inner), None);
        prop_assert!(find_broken_rule(&foreign, &inner).is_some());
        prop_assert!(find_broken_rule(&outside, &inner).is_some());
        prop_assert_eq!(find_broken_rule(&foreign, &public), None);
    }

    #[test]
    fn test_find_broken_rule_property_a_feature_hides_its_files(
        module in select(TOP_MODULES.to_vec()),
        feature in NAME,
        file in NAME,
    ) {
        let path = format!("{module}/features/{feature}.rs");

        let open = find_broken_rule(&path, &format!("pub mod {file};"));
        let hidden = find_broken_rule(&path, &format!("mod {file};"));

        prop_assert!(open.is_some());
        prop_assert_eq!(hidden, None);
    }

    #[test]
    fn test_find_broken_rule_property_base_modules_stay_below(
        base in select(BASE_MODULES.to_vec()),
        top in select(TOP_MODULES.to_vec()),
    ) {
        let needs = |module: &str| {
            format!("any = {{ version = \"0.1.0\", path = \"../{module}\" }}")
        };

        let base_file = format!("{base}/Cargo.toml");
        let top_file = format!("{top}/Cargo.toml");

        prop_assert!(find_broken_rule(&base_file, &needs(top)).is_some());
        prop_assert_eq!(find_broken_rule(&top_file, &needs(base)), None);
    }
}
