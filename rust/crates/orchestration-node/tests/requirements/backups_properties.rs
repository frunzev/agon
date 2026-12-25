use orchestration_requirements::requirement_files::load_requirement_feature;
use orchestration_requirements::scenario_running::run_scenario;
use proptest::prelude::*;

use crate::backups_steps::{BACKUPS_FEATURE, list_backup_steps};
use crate::backups_world::BackupsWorld;
use crate::communication_properties::MACHINE_PATTERN;
use crate::fleet_text::describe;
use crate::scenario_variation::{distinct_values, vary_named_scenario};

const PROPERTY_CASES: u32 = 1;
const TITLE_PATTERN: &str = "[A-Z][a-z]{3,8} [a-z]{3,8}";
const ONE_MACHINE: &[&str] = &[MACHINE_PATTERN];
const TWO_MACHINES: &[&str] = &[MACHINE_PATTERN, MACHINE_PATTERN];
const TWO_MACHINES_AND_TITLE: &[&str] =
    &[MACHINE_PATTERN, MACHINE_PATTERN, TITLE_PATTERN];
const THREE_MACHINES_AND_TITLE: &[&str] = &[
    MACHINE_PATTERN,
    MACHINE_PATTERN,
    MACHINE_PATTERN,
    TITLE_PATTERN,
];

fn run_varied_scenario(
    scenario_name: &str,
    literals: &[&str],
    replacements: &[String],
) -> Result<(), String> {
    let feature =
        load_requirement_feature(BACKUPS_FEATURE).map_err(describe)?;
    let varied =
        vary_named_scenario(feature, scenario_name, literals, replacements)?;
    let mut world = BackupsWorld::default();
    run_scenario(&varied, &list_backup_steps(), &mut world).map_err(describe)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(PROPERTY_CASES))]
    #[test]
    fn test_save_task_property_reaches_every_backup(
        replacements in distinct_values(THREE_MACHINES_AND_TITLE),
    ) {
        let outcome = run_varied_scenario(
            "Every saved change reaches each backup",
            &["laptop", "desktop", "mini", "Fix login"],
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_stop_answering_property_makes_the_backup_active(
        replacements in distinct_values(TWO_MACHINES_AND_TITLE),
    ) {
        let outcome = run_varied_scenario(
            "A backup takes over when the app server stops",
            &["laptop", "desktop", "Fix login"],
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_send_change_to_backup_property_is_refused(
        replacements in distinct_values(TWO_MACHINES),
    ) {
        let outcome = run_varied_scenario(
            "A backup refuses changes while the app server runs",
            &["laptop", "desktop"],
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_receive_tampered_copy_property_keeps_the_earlier_one(
        replacements in distinct_values(TWO_MACHINES),
    ) {
        let outcome = run_varied_scenario(
            "A backup refuses a tampered copy",
            &["laptop", "desktop"],
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_revoke_machine_property_ends_its_backup(
        replacements in distinct_values(TWO_MACHINES),
    ) {
        let outcome = run_varied_scenario(
            "A revoked machine stops keeping a backup",
            &["laptop", "desktop"],
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_ask_to_keep_backup_property_refuses_every_runner(
        replacements in distinct_values(ONE_MACHINE),
    ) {
        let outcome = run_varied_scenario(
            "Only a client machine can keep a backup",
            &["office-pc"],
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_turn_on_backups_property_starts_a_copy(
        replacements in distinct_values(TWO_MACHINES),
    ) {
        let outcome = run_varied_scenario(
            "A machine chosen for backups starts keeping a copy",
            &["laptop", "desktop"],
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_turn_off_backups_property_deletes_the_copy(
        replacements in distinct_values(ONE_MACHINE),
    ) {
        let outcome = run_varied_scenario(
            "A machine taken off backups deletes its copy",
            &["desktop"],
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_turn_on_backups_only_for_property_spares_other_machines(
        replacements in distinct_values(TWO_MACHINES_AND_TITLE),
    ) {
        let outcome = run_varied_scenario(
            "A machine not chosen keeps no copy",
            &["laptop", "desktop", "Fix login"],
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }
}
