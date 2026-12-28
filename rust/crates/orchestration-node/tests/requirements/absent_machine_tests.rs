use orchestration_requirements::requirement_files::load_requirement_feature;
use orchestration_requirements::scenario_running::run_tagged_scenarios;
use proptest::prelude::*;

use crate::bound_features::SERVER_TAG;
use crate::fleet_text::describe;
use crate::notifications_steps::{
    NOTIFICATIONS_FEATURE, list_notification_steps,
};
use crate::notifications_world::NotificationsWorld;
use crate::runners_properties::{TWO_RUNNERS_FILE_TASK, run_varied_scenario};
use crate::runners_steps::{RUNNERS_FEATURE, list_runner_steps};
use crate::runners_world::RunnersWorld;
use crate::scenario_variation::distinct_values;
use crate::terminal_lifecycle_properties::{
    TWO_MACHINES, check_lost_link_ends_the_shell,
};

const PROPERTY_CASES: u32 = 1;
const NO_SHRINKING: u32 = 0;

#[test]
fn runners_server_scenarios_pass() -> Result<(), String> {
    let feature =
        load_requirement_feature(RUNNERS_FEATURE).map_err(describe)?;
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
