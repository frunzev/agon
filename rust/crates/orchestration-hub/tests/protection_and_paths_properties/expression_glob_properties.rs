use orchestration_hub::workspace_mounts::CONTAINER_WORKSPACE_DIRECTORY;
use proptest::prelude::*;

use crate::protection_and_paths_properties::hook_running::{
    HOOK_CASES, any_home, any_name, decide_read, hook_for,
};

fn workspace_path(names: &[&str]) -> String {
    format!("{CONTAINER_WORKSPACE_DIRECTORY}/{}", names.join("/"))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(HOOK_CASES))]

    #[test]
    fn test_describe_segment_expression_property_ascii_case_is_ignored(
        name in "[a-z][a-z0-9.-]{0,8}",
        home in any_home(),
    ) {
        let hook = hook_for(&[name.to_ascii_uppercase()]);

        let path = workspace_path(&[&name]);

        prop_assert!(decide_read(&hook, &home, &path)?);
    }

    #[test]
    fn test_trim_folder_wildcards_property_any_folders_alone_protect_all(
        place in prop_oneof![Just("~/"), Just("/")],
        inner in proptest::collection::vec(any_name(), 1..4),
        home in any_home(),
    ) {
        let hook = hook_for(&[format!("{place}**")]);
        let start = if place == "/" { String::new() } else { home.clone() };

        let path = format!("{start}/{}", inner.join("/"));

        prop_assert!(decide_read(&hook, &home, &path)?, "{}", path);
    }

    #[test]
    fn test_trim_folder_wildcards_property_home_folders_stay_under_home(
        folders in proptest::collection::vec(any_name(), 0..3),
        name in any_name(),
        home in any_home(),
    ) {
        let hook = hook_for(&[format!("~/**/{name}")]);
        let mut names = folders.clone();
        names.push(name);

        let under_home = format!("{home}/{}", names.join("/"));
        let elsewhere = format!(
            "{CONTAINER_WORKSPACE_DIRECTORY}/{}",
            names.join("/"),
        );

        prop_assert!(decide_read(&hook, &home, &under_home)?);
        prop_assert!(!decide_read(&hook, &home, &elsewhere)?);
    }
}
