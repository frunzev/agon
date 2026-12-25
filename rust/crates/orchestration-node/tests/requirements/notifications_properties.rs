use orchestration_requirements::requirement_files::load_requirement_feature;
use orchestration_requirements::scenario_running::run_scenario;
use proptest::prelude::*;

use crate::communication_properties::MACHINE_PATTERN;
use crate::fleet_text::describe;
use crate::notifications_steps::{
    NOTIFICATIONS_FEATURE, list_notification_steps,
};
use crate::notifications_world::NotificationsWorld;
use crate::scenario_variation::{distinct_values, vary_named_scenario};

const PROPERTY_CASES: u32 = 1;
const TITLE_PATTERN: &str = "[A-Z][a-z]{3,8} [a-z]{3,8}";
const ONE_MACHINE: &[&str] = &[MACHINE_PATTERN];
const ONE_TITLE: &[&str] = &[TITLE_PATTERN];
const THREE_MACHINES: &[&str] =
    &[MACHINE_PATTERN, MACHINE_PATTERN, MACHINE_PATTERN];

fn run_with_notice(
    scenario_name: &str,
    subject: &str,
    notice_ending: &str,
    replacements: &[String],
) -> Result<(), String> {
    let new_subject = replacements.first().ok_or("nothing is replaced")?;
    let old_notice = format!("{subject} {notice_ending}");
    let mut literals = vec![subject, old_notice.as_str()];
    literals.extend(["laptop", "phone"]);
    let new_notice = format!("{new_subject} {notice_ending}");
    let mut new_literals = vec![new_subject.clone(), new_notice];
    new_literals.extend_from_slice(&replacements[1..]);
    run_varied_scenario(scenario_name, &literals, &new_literals)
}

fn run_varied_scenario(
    scenario_name: &str,
    literals: &[&str],
    replacements: &[String],
) -> Result<(), String> {
    let feature =
        load_requirement_feature(NOTIFICATIONS_FEATURE).map_err(describe)?;
    let varied =
        vary_named_scenario(feature, scenario_name, literals, replacements)?;
    let mut world = NotificationsWorld::default();
    run_scenario(&varied, &list_notification_steps(), &mut world)
        .map_err(describe)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(PROPERTY_CASES))]
    #[test]
    fn test_stop_answering_property_reaches_every_client(
        replacements in distinct_values(THREE_MACHINES),
    ) {
        let outcome = run_with_notice(
            "A runner that stops answering is reported to every client",
            "office-pc",
            "is offline",
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_keep_backup_property_reports_a_silent_backup(
        replacements in distinct_values(THREE_MACHINES),
    ) {
        let outcome = run_with_notice(
            "A backup that stops answering is reported to every client",
            "desktop",
            "is offline",
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_stay_silent_property_is_notified_once(
        replacements in distinct_values(ONE_MACHINE),
    ) {
        let outcome = run_with_notice(
            "One outage is notified only once",
            "office-pc",
            "is offline",
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_answer_again_property_is_notified(
        replacements in distinct_values(ONE_MACHINE),
    ) {
        let outcome = run_with_notice(
            "A machine that comes back is reported as back online",
            "office-pc",
            "is back online",
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_restart_app_server_property_reports_no_outage(
        replacements in distinct_values(ONE_MACHINE),
    ) {
        let outcome = run_varied_scenario(
            "An app server that starts again reports no false outage",
            &["office-pc"],
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_reach_person_step_property_is_notified(
        replacements in distinct_values(ONE_TITLE),
    ) {
        let outcome = run_with_notice(
            "A task waiting for the user's answer is notified",
            "Release",
            "waits for your answer",
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_start_task_property_reports_a_missing_runner(
        replacements in distinct_values(ONE_TITLE),
    ) {
        let outcome = run_with_notice(
            "A task waiting for a runner is notified",
            "Fix login",
            "waits for a runner",
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_ask_to_push_property_is_notified(
        replacements in distinct_values(ONE_TITLE),
    ) {
        let outcome = run_with_notice(
            "A push waiting for approval is notified to every client",
            "Fix login",
            "needs your approval",
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_ask_to_run_command_property_is_notified(
        replacements in distinct_values(ONE_TITLE),
    ) {
        let outcome = run_with_notice(
            "A risky command waiting for approval is notified",
            "Fix login",
            "needs your approval",
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }
}
