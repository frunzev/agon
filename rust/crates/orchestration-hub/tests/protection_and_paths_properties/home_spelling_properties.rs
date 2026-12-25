use proptest::prelude::*;

use crate::protection_and_paths_properties::hook_running::{
    HOOK_CASES, any_home, any_name, decide_command, decide_read, hook_for,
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

fn any_hidden_ending() -> impl Strategy<Value = String> {
    prop_oneof![Just(""), Just("/"), Just("/**"), Just("/*")]
        .prop_map(str::to_owned)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(HOOK_CASES))]

    #[test]
    fn test_write_protected_files_hook_property_both_home_spellings_match(
        home in any_home(),
        hidden_folder in any_name(),
        ending in any_hidden_ending(),
        file_name in any_name(),
        spelling in any_home_spelling(),
    ) {
        let below_home = format!("{hidden_folder}{ending}");
        let absolute_hook = hook_for(&[format!("{home}/{below_home}")]);
        let marked_hook = hook_for(&[format!("~/{below_home}")]);
        let short_path = format!("{spelling}{hidden_folder}/{file_name}");
        let full_path = format!("{home}/{hidden_folder}/{file_name}");

        for hook in [&absolute_hook, &marked_hook] {
            for path in [&short_path, &full_path] {
                let command = format!("echo hello > {path}");
                prop_assert!(decide_command(hook, &home, &command)?);
            }
            prop_assert!(decide_read(hook, &home, &full_path)?);
        }
    }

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
