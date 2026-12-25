use std::collections::BTreeSet;

use orchestration_requirements::requirement_files::load_requirement_feature;
use orchestration_requirements::scenario_running::run_scenario;
use proptest::prelude::*;

use crate::fleet_text::describe;
use crate::machine_roles_steps::{
    MACHINE_ROLES_FEATURE, list_machine_role_steps,
};
use crate::machine_roles_world::MachineRolesWorld;
use crate::scenario_variation::vary_named_scenario;

const PROPERTY_CASES: u32 = 4;
const MACHINE_NAME_PATTERN: &str = "[a-z]{3,8}-[a-z]{2,4}";
const ROLE_WORD_PATTERN: &str = "[A-Z][a-z]{3,8}";
const ALLOWED_ROLE_WORDS: [&str; 3] = ["Client", "Runner", "Both"];
const PAIRED_ROLE_ROWS: [&str; 3] = [
    "A machine is paired with the role chosen for it (Client, takes no runs)",
    "A machine is paired with the role chosen for it (Runner, takes runs)",
    "A machine is paired with the role chosen for it (Both, takes runs)",
];
const SETUP_ROLE_ROWS: [&str; 3] = [
    "The command line sets up a machine with any role (Client)",
    "The command line sets up a machine with any role (Runner)",
    "The command line sets up a machine with any role (Both)",
];
const ROLE_CHANGE_ROWS: [&str; 3] = [
    "A client changes the role of another device (Client, Both, takes runs)",
    concat!(
        "A client changes the role of another device ",
        "(Runner, Client, takes no runs)",
    ),
    "A client changes the role of another device (Both, Runner, takes runs)",
];

fn run_varied_scenario(
    scenario_name: &str,
    literals: &[&str],
    replacements: &[String],
) -> Result<(), String> {
    let feature =
        load_requirement_feature(MACHINE_ROLES_FEATURE).map_err(describe)?;
    let varied =
        vary_named_scenario(feature, scenario_name, literals, replacements)?;
    let mut world = MachineRolesWorld::default();
    run_scenario(&varied, &list_machine_role_steps(), &mut world)
        .map_err(describe)
}

fn are_distinct(values: &[String]) -> bool {
    let distinct: BTreeSet<&String> = values.iter().collect();
    distinct.len() == values.len()
}

fn distinct_machine_names(count: usize) -> impl Strategy<Value = Vec<String>> {
    prop::collection::vec(MACHINE_NAME_PATTERN, count)
        .prop_filter("the names are distinct", |names| are_distinct(names))
}

fn unknown_role_word() -> impl Strategy<Value = String> {
    ROLE_WORD_PATTERN.prop_filter("the role is unknown", |role_word| {
        !ALLOWED_ROLE_WORDS.contains(&role_word.as_str())
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(PROPERTY_CASES))]

    #[test]
    fn test_pairing_with_a_chosen_role_property_keeps_that_role(
        row in 0..PAIRED_ROLE_ROWS.len(),
        names in distinct_machine_names(1),
    ) {
        let outcome =
            run_varied_scenario(PAIRED_ROLE_ROWS[row], &["home-pc"], &names);
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_claiming_another_role_property_is_always_refused(
        names in distinct_machine_names(1),
    ) {
        let outcome = run_varied_scenario(
            "A machine cannot change its own role",
            &["home-pc"],
            &names,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_logging_in_again_property_brings_the_runner_back(
        names in distinct_machine_names(1),
    ) {
        let outcome = run_varied_scenario(
            "A runner keeps working with its window closed",
            &["home-pc"],
            &names,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_setup_command_property_pairs_with_the_given_role(
        row in 0..SETUP_ROLE_ROWS.len(),
        names in distinct_machine_names(1),
    ) {
        let outcome =
            run_varied_scenario(SETUP_ROLE_ROWS[row], &["home-pc"], &names);
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_headless_setup_property_pairs_without_a_screen(
        names in distinct_machine_names(1),
    ) {
        let outcome = run_varied_scenario(
            "The command line works on a machine with no screen",
            &["build-server"],
            &names,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_setup_words_property_match_the_approving_client(
        names in distinct_machine_names(2),
    ) {
        let outcome = run_varied_scenario(
            "The command line shows the fingerprint words to compare",
            &["laptop", "home-pc"],
            &names,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_unknown_role_property_is_refused_before_pairing(
        role_word in unknown_role_word(),
    ) {
        let outcome = run_varied_scenario(
            "An unknown role is refused with the allowed ones",
            &["Server"],
            &[role_word],
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_change_role_on_client_property_gives_the_new_role(
        row in 0..ROLE_CHANGE_ROWS.len(),
        names in distinct_machine_names(2),
    ) {
        let outcome = run_varied_scenario(
            ROLE_CHANGE_ROWS[row],
            &["home-pc", "laptop"],
            &names,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_try_to_change_role_property_keeps_the_last_client(
        names in distinct_machine_names(1),
    ) {
        let outcome = run_varied_scenario(
            "The last client keeps its role",
            &["laptop"],
            &names,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_try_to_change_role_property_keeps_a_busy_runner(
        names in distinct_machine_names(1),
    ) {
        let outcome = run_varied_scenario(
            "A runner with running tasks keeps its role",
            &["home-pc"],
            &names,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_try_to_pair_once_more_property_is_always_refused(
        names in distinct_machine_names(1),
    ) {
        let outcome = run_varied_scenario(
            "A device that is already registered cannot pair again",
            &["home-pc"],
            &names,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_pair_reinstalled_machine_property_replaces_the_old_one(
        names in distinct_machine_names(1),
    ) {
        let outcome = run_varied_scenario(
            "A reinstalled device takes its old place",
            &["home-pc"],
            &names,
        );
        prop_assert_eq!(outcome, Ok(()));
    }
}
