use orchestration_hub::workspace_mounts::CONTAINER_WORKSPACE_DIRECTORY;
use proptest::prelude::*;

use crate::protection_and_paths_properties::hook_running::{
    HOOK_CASES, any_home, any_name, decide_read, hook_for,
};

fn join_path(start: &str, names: &[String]) -> String {
    let mut path = start.to_owned();
    for name in names {
        path.push('/');
        path.push_str(name);
    }
    path
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(HOOK_CASES))]

    #[test]
    fn test_describe_pattern_expression_property_home_names_stay_in_home(
        names in proptest::collection::vec(any_name(), 1..3),
        folders in proptest::collection::vec(any_name(), 0..2),
        home in any_home(),
    ) {
        let hook = hook_for(&[format!("~/{}", names.join("/"))]);

        let in_home = join_path(&home, &names);
        let elsewhere = join_path(
            &join_path(CONTAINER_WORKSPACE_DIRECTORY, &folders),
            &names,
        );

        prop_assert!(decide_read(&hook, &home, &in_home)?);
        prop_assert!(!decide_read(&hook, &home, &elsewhere)?);
    }

    #[test]
    fn test_describe_whole_place_expression_property_home_is_only_home(
        names in proptest::collection::vec(any_name(), 1..3),
        home in any_home(),
    ) {
        let hook = hook_for(&["~/**".to_owned()]);

        let elsewhere = join_path(CONTAINER_WORKSPACE_DIRECTORY, &names);

        prop_assert!(!decide_read(&hook, &home, &elsewhere)?);
    }
}
