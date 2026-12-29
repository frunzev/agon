use proptest::prelude::{
    Strategy, prop_assert, prop_assert_eq, prop_oneof, proptest,
};
use proptest::sample::select;

use crate::broken_rules::find_broken_rule;
use crate::layout::{MODULES, PARTS_BEFORE_THE_SPLIT};

const NAME: &str = "[a-z]{1,8}_[a-z]{1,8}";
const ITEM: &str = "[A-Z][a-z]{1,8}";
const START_PARTS: [&str; 2] = ["server", "device"];

fn old_part() -> impl Strategy<Value = &'static str> {
    select(PARTS_BEFORE_THE_SPLIT.to_vec())
        .prop_filter("a part of the app in Rust", |part| {
            !["gherkin", "ui"].contains(part)
        })
}

fn connecting_folder() -> impl Strategy<Value = String> {
    prop_oneof![
        select(START_PARTS.to_vec()).prop_map(|part| format!("start/{part}")),
        old_part().prop_map(str::to_owned),
    ]
}

proptest! {
    #[test]
    fn test_find_broken_rule_property_only_the_connecting_parts_import_modules(
        module in select(MODULES.to_vec()),
        connecting in connecting_folder(),
        file in NAME,
        item in ITEM,
    ) {
        let imports = [
            format!("use agon_{module}::{item};"),
            format!("use agon_{module} as {file};"),
            format!("agon_{module}::{item}::new()"),
        ];
        let folder = format!("../../modules/{module}");
        let needs = [
            format!("agon-{module} = {{ path = \"{folder}\" }}"),
            format!("agon-{module}.workspace = true"),
            format!("{file} = {{ package = \"agon-{module}\" }}"),
            format!("{file} = {{ path = \"{folder}\" }}"),
        ];
        let other = MODULES.into_iter().find(|name| *name != module);
        let neighbour = format!("modules/{}", other.unwrap_or_default());

        for outsider in ["gherkin", "shared", &neighbour] {
            for import in &imports {
                let code = format!("{outsider}/{file}.rs");
                prop_assert!(find_broken_rule(&code, import).is_some());
            }
            for need in &needs {
                let recipe = format!("{outsider}/Cargo.toml");
                prop_assert!(find_broken_rule(&recipe, need).is_some());
            }
        }
        for import in &imports {
            let code = format!("{connecting}/{file}.rs");
            prop_assert_eq!(find_broken_rule(&code, import), None);
        }
        for need in &needs {
            let recipe = format!("{connecting}/Cargo.toml");
            prop_assert_eq!(find_broken_rule(&recipe, need), None);
        }
    }

    #[test]
    fn test_find_broken_rule_property_nobody_imports_the_start(
        module in select(MODULES.to_vec()),
        part in old_part(),
        start in select(START_PARTS.to_vec()),
        name in NAME,
    ) {
        let lines = [
            format!("use agon_start_{start}::{name};"),
            format!("agon-start-{start} = {{ path = \"../start\" }}"),
            format!("{name} = {{ path = \"../../start/{start}\" }}"),
        ];
        let places = [
            format!("modules/{module}/api.rs"),
            format!("modules/{module}/Cargo.toml"),
            format!("modules/{module}/shared/{name}.rs"),
            format!("modules/{module}/features/{name}/server.rs"),
            format!("shared/{name}.rs"),
            format!("{part}/{name}.rs"),
            format!("{part}/Cargo.toml"),
            format!("gherkin/{name}.rs"),
        ];

        for place in &places {
            for line in &lines {
                prop_assert!(find_broken_rule(place, line).is_some());
            }
        }
    }

    #[test]
    fn test_find_broken_rule_property_connecting_parts_use_no_inner_path(
        module in select(MODULES.to_vec()),
        connecting in connecting_folder(),
        inner in select(vec!["features", "shared"]),
        name in NAME,
        item in ITEM,
    ) {
        let code = format!("{connecting}/{name}.rs");
        let folder = format!("../../modules/{module}");
        let past_the_api = [
            format!("use agon_{module}::{inner}::{name};"),
            format!("use agon_{module}::{{{inner}::{name}, {item}}};"),
            format!("#[path = \"{folder}/{inner}/{name}.rs\"]"),
            format!("#[path = \"{folder}/api.rs\"]"),
        ];
        let by_api = format!("use agon_{module}::{{{item}, {name}}};");

        for line in past_the_api {
            prop_assert!(find_broken_rule(&code, &line).is_some());
        }
        prop_assert_eq!(find_broken_rule(&code, &by_api), None);
    }

    #[test]
    fn test_find_broken_rule_property_a_module_names_itself_in_its_recipe(
        module in select(MODULES.to_vec()),
    ) {
        let recipe = format!("modules/{module}/Cargo.toml");
        let name = format!("name = \"agon-{module}\"");

        prop_assert_eq!(find_broken_rule(&recipe, &name), None);
    }
}
