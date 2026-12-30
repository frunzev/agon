use proptest::prelude::{Strategy, prop_assert, prop_assert_eq, proptest};
use proptest::sample::select;

use crate::broken_rules::find_broken_rule;
use crate::layout::MODULES;

const NAME: &str = "[a-z]{1,8}_[a-z]{1,8}";
const ITEM: &str = "[A-Z][a-z]{1,8}";
const START_PARTS: [&str; 3] = ["server", "device", "device/ffi"];
const SHARED_PARTS: [&str; 3] =
    ["shared", "shared/gherkin", "shared/secure_enclave"];
const START_PACKAGES: [&str; 3] = ["ffi", "node", "server"];
const OLD_PACKAGES: [&str; 6] =
    ["api", "core", "hub", "p2p", "runner", "security"];

fn start_folder() -> impl Strategy<Value = String> {
    select(START_PARTS.to_vec()).prop_map(|part| format!("start/{part}"))
}

proptest! {
    #[test]
    fn test_find_broken_rule_property_what_lies_below_imports_no_module(
        module in select(MODULES.to_vec()),
        connecting in start_folder(),
        file in NAME,
        item in ITEM,
    ) {
        let imports = [
            format!("use agon_modules::{module}::{item};"),
            format!("use agon_modules as {file};"),
            format!("agon_modules::{module}::{item}::new()"),
        ];
        let needs = [
            "agon-modules = { path = \"../modules\" }".to_owned(),
            "agon-modules.workspace = true".to_owned(),
            format!("{file} = {{ package = \"agon-modules\" }}"),
            format!("{file} = {{ path = \"../modules\" }}"),
        ];

        for outsider in SHARED_PARTS {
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
        start in select(START_PARTS.to_vec()),
        package in select(START_PACKAGES.to_vec()),
        name in NAME,
    ) {
        let lines = [
            format!("use agon_start_{start}::{name};"),
            format!("agon-start-{start} = {{ path = \"../start\" }}"),
            format!("{name} = {{ path = \"../../start/{start}\" }}"),
            format!("use orchestration_{package}::{name};"),
            format!("orchestration-{package} = {{ version = \"0.1.0\" }}"),
            format!("orchestration-{package}.workspace = true"),
        ];
        let places = [
            format!("modules/{module}/api.rs"),
            "modules/Cargo.toml".to_owned(),
            format!("modules/{module}/shared/{name}.rs"),
            format!("modules/{module}/features/{name}/server.rs"),
            format!("shared/{name}.rs"),
            "shared/Cargo.toml".to_owned(),
            format!("shared/gherkin/{name}.rs"),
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
        connecting in start_folder(),
        inner in select(vec!["features", "shared"]),
        name in NAME,
        item in ITEM,
    ) {
        let code = format!("{connecting}/{name}.rs");
        let folder = format!("../../modules/{module}");
        let past_the_api = [
            format!("#[path = \"{folder}/{inner}/{name}.rs\"]"),
            format!("#[path = \"{folder}/api.rs\"]"),
            format!("use agon_modules::{module}::{inner}::{item};"),
        ];
        let by_api =
            format!("use agon_modules::{module}::{{{item}, {name}}};");
        let tests = format!("path = \"{folder}/tests/program/main.rs\"");

        for line in past_the_api {
            prop_assert!(find_broken_rule(&code, &line).is_some());
        }
        prop_assert_eq!(find_broken_rule(&code, &by_api), None);
        prop_assert_eq!(find_broken_rule(&code, &tests), None);
    }

    #[test]
    fn test_find_broken_rule_property_no_old_package_is_left(
        module in select(MODULES.to_vec()),
        connecting in start_folder(),
        package in select(OLD_PACKAGES.to_vec()),
        name in NAME,
    ) {
        let places = [
            "modules/Cargo.toml".to_owned(),
            format!("modules/{module}/shared/{name}.rs"),
            format!("shared/{name}.rs"),
            format!("{connecting}/Cargo.toml"),
            format!("{connecting}/{name}.rs"),
        ];
        let lines = [
            format!("use orchestration_{package}::{name};"),
            format!("orchestration-{package} = {{ version = \"0.1.0\" }}"),
            format!("{name} = {{ package = \"orchestration-{package}\" }}"),
        ];

        for place in &places {
            for line in &lines {
                prop_assert!(find_broken_rule(place, line).is_some());
            }
        }
    }

    #[test]
    fn test_find_broken_rule_property_the_modules_need_only_what_is_shared(
        folder in NAME,
    ) {
        let recipe = "modules/Cargo.toml";
        let shared = [
            "agon-shared = { path = \"../shared\" }",
            "enclave = { path = \"../shared/secure_enclave\" }",
        ];
        let outside = [
            format!("{folder} = {{ path = \"../{folder}\" }}"),
            format!("{folder} = {{ path = \"../shared{folder}\" }}"),
        ];

        for need in shared {
            prop_assert_eq!(find_broken_rule(recipe, need), None);
        }
        for need in &outside {
            prop_assert!(find_broken_rule(recipe, need).is_some());
        }
    }
}
