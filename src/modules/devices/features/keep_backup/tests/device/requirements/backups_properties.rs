use orchestration_requirements::scenario_running::run_scenario;
use proptest::prelude::*;

use crate::keep_backup::device::requirements::backups_steps::list_backup_steps;
use crate::support::error_description::describe;
use crate::support::requirements::backups_world::BackupsWorld;
use crate::support::requirements::bound_features::{
    BACKUPS_FEATURE, load_bound_rules,
};
use crate::support::requirements::communication_properties::MACHINE_PATTERN;
use crate::support::requirements::scenario_variation::{
    distinct_values, vary_named_scenario,
};

const PROPERTY_CASES: u32 = 1;
const TITLE_PATTERN: &str = "[A-Z][a-z]{3,8} [a-z]{3,8}";
const FILE_NAME_PATTERN: &str = "[a-z][a-z0-9 _-]{0,12}[a-z]\\.[a-z]{1,4}";
const ONE_MACHINE: &[&str] = &[MACHINE_PATTERN];
const FILE_MACHINE_AND_TITLE: &[&str] =
    &[FILE_NAME_PATTERN, MACHINE_PATTERN, TITLE_PATTERN];
const MACHINE_AND_TWO_TITLES: &[&str] =
    &[MACHINE_PATTERN, TITLE_PATTERN, TITLE_PATTERN];
const TWO_MACHINES: &[&str] = &[MACHINE_PATTERN, MACHINE_PATTERN];
const THREE_MACHINES: &[&str] =
    &[MACHINE_PATTERN, MACHINE_PATTERN, MACHINE_PATTERN];
const THREE_MACHINES_AND_TITLE: &[&str] = &[
    MACHINE_PATTERN,
    MACHINE_PATTERN,
    MACHINE_PATTERN,
    TITLE_PATTERN,
];
const FOUR_MACHINES_AND_TITLE: &[&str] = &[
    MACHINE_PATTERN,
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
    let feature = load_bound_rules(BACKUPS_FEATURE)?;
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
    fn test_order_servers_property_no_device_asks_a_revoked_one(
        replacements in distinct_values(THREE_MACHINES),
    ) {
        let outcome = run_varied_scenario(
            "No device asks a revoked app server",
            &["laptop", "mini", "desktop"],
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_compare_groups_property_a_returning_device_finds_the_new_server(
        replacements in distinct_values(THREE_MACHINES_AND_TITLE),
    ) {
        let outcome = run_varied_scenario(
            "A device that was off follows the new app server",
            &["laptop", "mini", "desktop", "Fix login"],
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_compare_groups_property_no_helper_of_a_revoked_server_leads(
        replacements in distinct_values(FOUR_MACHINES_AND_TITLE),
    ) {
        let outcome = run_varied_scenario(
            "A device that was off follows no device that the revoked app \
             server let in",
            &["laptop", "mini", "desktop", "helper", "Fix login"],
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
    fn test_take_over_property_an_unreached_backup_stays_a_backup(
        replacements in distinct_values(TWO_MACHINES),
    ) {
        let outcome = run_varied_scenario(
            "A backup that has not reached the app server does not take over",
            &["laptop", "desktop"],
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_take_over_property_a_revoked_app_server_stays_out(
        replacements in distinct_values(TWO_MACHINES),
    ) {
        let outcome = run_varied_scenario(
            "A revoked app server does not take its place back",
            &["laptop", "desktop"],
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_take_over_property_sent_files_still_open(
        replacements in distinct_values(FILE_MACHINE_AND_TITLE),
    ) {
        let outcome = run_varied_scenario(
            "Files sent in chats are still there after a takeover",
            &["notes.txt", "desktop", "Fix login"],
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_hold_unknown_work_property_only_deleted_work_goes(
        replacements in distinct_values(MACHINE_AND_TWO_TITLES),
    ) {
        let outcome = run_varied_scenario(
            "An app server with older data takes no work from a runner",
            &["office-pc", "Fix login", "Add search"],
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_take_out_of_workspace_property_a_backup_machine_stays(
        replacements in distinct_values(TWO_MACHINES),
    ) {
        let outcome = run_varied_scenario(
            "A backup machine is not taken out of its workspace",
            &["laptop", "desktop"],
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
}
