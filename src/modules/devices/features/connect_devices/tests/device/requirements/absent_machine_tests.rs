use orchestration_requirements::requirement_files::load_requirement_feature;
use orchestration_requirements::scenario_running::run_tagged_scenarios;
use proptest::prelude::*;

use crate::support::error_description::describe;
use crate::support::requirements::bound_features::{
    NOTIFICATIONS_FEATURE, RUN_AGENT_FEATURE, SERVER_TAG, load_bound_rules,
};
use crate::support::requirements::notifications_steps::list_notification_steps;
use crate::support::requirements::notifications_world::NotificationsWorld;
use crate::support::requirements::runners_properties::{
    TWO_RUNNERS_FILE_TASK, run_varied_scenario,
};
use crate::support::requirements::runners_steps::list_runner_steps;
use crate::support::requirements::runners_world::RunnersWorld;
use crate::support::requirements::scenario_variation::distinct_values;
use crate::support::requirements::terminal_lifecycle_properties::{
    TWO_MACHINES, check_lost_link_ends_the_shell,
};

const PROPERTY_CASES: u32 = 1;
const NO_SHRINKING: u32 = 0;

#[test]
fn runners_server_scenarios_pass() -> Result<(), String> {
    let feature = load_bound_rules(RUN_AGENT_FEATURE)?;
    let steps = list_runner_steps();
    run_tagged_scenarios(&feature, SERVER_TAG, &steps, RunnersWorld::default)
        .map_err(describe)
}

#[test]
fn notifications_server_scenarios_pass() -> Result<(), String> {
    let feature =
        load_requirement_feature(NOTIFICATIONS_FEATURE).map_err(describe)?;
    let steps = list_notification_steps();
    let create_world = NotificationsWorld::default;
    run_tagged_scenarios(&feature, SERVER_TAG, &steps, create_world)
        .map_err(describe)
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: PROPERTY_CASES,
        max_shrink_iters: NO_SHRINKING,
        ..ProptestConfig::default()
    })]

    #[test]
    fn test_committed_work_property_goes_on_at_another_runner(
        values in distinct_values(TWO_RUNNERS_FILE_TASK),
    ) {
        let outcome = run_varied_scenario(
            "Work the agent committed is not lost",
            &["office-pc", "home-pc", "src/login.rs", "Fix login"],
            &values,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_serve_terminal_property_a_lost_link_ends_the_shell(
        machine_names in distinct_values(TWO_MACHINES),
    ) {
        let outcome = check_lost_link_ends_the_shell(&machine_names);
        prop_assert_eq!(outcome, Ok(()));
    }
}
