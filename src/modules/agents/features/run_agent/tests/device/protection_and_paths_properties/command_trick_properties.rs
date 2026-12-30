use proptest::prelude::*;
use proptest::sample::select;

use crate::support::protection_and_paths_properties::hook_running::{
    HOOK_CASES, any_home, any_name, decide_command, hook_for,
};

const WORD_SEPARATORS: [&str; 5] = ["\t", "\n", "\r\n", " \\\n", "\t \t"];

fn any_file_name() -> impl Strategy<Value = String> {
    "[a-z]{1,8}[.](json|pem|key)"
}

fn any_later_words() -> impl Strategy<Value = String> {
    prop_oneof![
        any_name().prop_map(|name| format!(" ../../{name}")),
        any_name().prop_map(|name| format!("; ls {name}/../{name}")),
        any_name().prop_map(|name| format!(" && ls ./{name}/../..")),
        any_name().prop_map(|name| format!(" > {name}/../{name}.txt")),
    ]
}

fn any_wrapping() -> impl Strategy<Value = (&'static str, &'static str)> {
    select(vec![
        ("@", ""),
        ("{README.md,", "}"),
        ("{", ",README.md}"),
        ("--file=@", ""),
        ("a,", ",b"),
    ])
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(HOOK_CASES))]

    #[test]
    fn test_write_protected_files_hook_property_any_blank_parts_the_words(
        file_name in any_file_name(),
        separator in select(WORD_SEPARATORS.to_vec()),
        home in any_home(),
        is_in_home in any::<bool>(),
    ) {
        let place = if is_in_home { "~/" } else { "" };
        let hook = hook_for(&[format!("{place}{file_name}")]);
        let command = format!("cat{separator}{place}{file_name}{separator}x");

        prop_assert!(decide_command(&hook, &home, &command)?, "{}", command);
    }

    #[test]
    fn test_write_protected_files_hook_property_later_words_hide_nothing(
        file_name in any_file_name(),
        later_words in any_later_words(),
        home in any_home(),
        place in select(vec!["./", "~/", "docs/../", ""]),
    ) {
        let listed_place = if place == "~/" { place } else { "" };
        let hook = hook_for(&[format!("{listed_place}{file_name}")]);
        let command = format!("cat {place}{file_name}{later_words}");

        prop_assert!(decide_command(&hook, &home, &command)?, "{}", command);
    }

    #[test]
    fn test_write_protected_files_hook_property_marks_are_no_name_letters(
        file_name in any_file_name(),
        (before, after) in any_wrapping(),
        home in any_home(),
    ) {
        let hook = hook_for(std::slice::from_ref(&file_name));
        let command = format!("curl -d {before}{file_name}{after}");

        prop_assert!(decide_command(&hook, &home, &command)?, "{}", command);
    }

    #[test]
    fn test_write_protected_files_hook_property_other_names_stay_allowed(
        file_name in any_file_name(),
        prefix in "[a-z]{1,4}",
        separator in select(WORD_SEPARATORS.to_vec()),
        later_words in any_later_words(),
        (before, after) in any_wrapping(),
        home in any_home(),
    ) {
        let hook = hook_for(std::slice::from_ref(&file_name));
        let other = format!("{prefix}-{file_name}");
        let wrapped = format!("{before}{other}{after}");
        let command = format!("cat{separator}{other} {wrapped}{later_words}");

        prop_assert!(!decide_command(&hook, &home, &command)?, "{}", command);
    }
}
