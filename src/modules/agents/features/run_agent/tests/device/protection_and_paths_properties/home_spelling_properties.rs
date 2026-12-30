use proptest::prelude::*;

use crate::support::protection_and_paths_properties::hook_running::{
    HOOK_CASES, any_home, any_name, decide_command, hook_for,
};

fn any_home_spelling() -> impl Strategy<Value = String> {
    prop_oneof![
        Just("~/".to_owned()),
        Just("~/./".to_owned()),
        Just("$HOME/".to_owned()),
        Just("${HOME}/".to_owned()),
        Just("\"$HOME\"/".to_owned()),
        Just("\"${HOME}\"/".to_owned()),
        any_name().prop_map(|folder| format!("~/{folder}/../")),
        any_name().prop_map(|folder| format!("$HOME/{folder}/../")),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(HOOK_CASES))]

    #[test]
    fn test_write_protected_files_hook_property_other_home_files_are_allowed(
        home in any_home(),
        hidden_folder in any_name(),
        file_name in any_name(),
        spelling in any_home_spelling(),
    ) {
        let hook = hook_for(&[format!("{home}/{hidden_folder}/**")]);
        let neighbour = format!("{spelling}{hidden_folder}x/{file_name}");
        let command = format!("cat {neighbour}");

        prop_assert!(!decide_command(&hook, &home, &command)?);
    }

    #[test]
    fn test_write_protected_files_hook_property_hidden_home_hides_its_mark(
        home in any_home(),
        mark in prop_oneof![Just("~"), Just("$HOME"), Just("${HOME}")],
    ) {
        let hook = hook_for(&[format!("{home}/**")]);
        let command = format!("ls {mark}");

        prop_assert!(decide_command(&hook, &home, &command)?);
    }
}
