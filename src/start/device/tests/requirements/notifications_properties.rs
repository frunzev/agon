use orchestration_requirements::requirement_files::load_requirement_feature;
use orchestration_requirements::scenario_running::run_scenario;
use proptest::prelude::*;

use crate::support::error_description::describe;
use crate::support::requirements::bound_features::NOTIFICATIONS_FEATURE;
use crate::support::requirements::notifications_steps::list_notification_steps;
use crate::support::requirements::notifications_world::NotificationsWorld;
use crate::support::requirements::scenario_variation::{
    distinct_values, vary_named_scenario,
};

const PROPERTY_CASES: u32 = 1;
const TITLE_PATTERN: &str = "[A-Z][a-z]{3,8} [a-z]{3,8}";
const ONE_TITLE: &[&str] = &[TITLE_PATTERN];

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
}
