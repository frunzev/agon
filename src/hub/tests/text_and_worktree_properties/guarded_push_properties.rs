use std::collections::BTreeMap;

use orchestration_hub::guarded_git::{
    GitEnvironment, guard_git, guard_git_push,
};
use proptest::prelude::*;
use proptest::sample::Index;

const SETTING_COUNT_VARIABLE: &str = "GIT_CONFIG_COUNT";
const SETTING_NAME_PREFIX: &str = "GIT_CONFIG_KEY_";
const SETTING_CHOICE_PREFIX: &str = "GIT_CONFIG_VALUE_";
const HOOKS_SETTING: &str = "core.hooksPath";

fn read_settings(environment: &GitEnvironment) -> BTreeMap<String, String> {
    let mut settings = BTreeMap::new();
    for (variable, name) in environment {
        if let Some(position) = variable.strip_prefix(SETTING_NAME_PREFIX) {
            let choice_variable = format!("{SETTING_CHOICE_PREFIX}{position}");
            let choice = environment[&choice_variable].clone();
            settings.insert(name.clone(), choice);
        }
    }
    settings
}

proptest! {
    #[test]
    fn test_guard_git_push_property_only_the_hooks_are_left_on(
        position in any::<Index>(),
    ) {
        let guarded: Vec<(String, String)> =
            read_settings(&guard_git()).into_iter().collect();
        let (name, choice) = position.get(&guarded);

        let push_environment = guard_git_push();
        let while_pushing = read_settings(&push_environment);

        let expected = (name != HOOKS_SETTING).then_some(choice);
        prop_assert_eq!(while_pushing.get(name), expected);
        let expected_count = (guarded.len() - 1).to_string();
        prop_assert_eq!(
            &push_environment[SETTING_COUNT_VARIABLE],
            &expected_count
        );
    }
}
