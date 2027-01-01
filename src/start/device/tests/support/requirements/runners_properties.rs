use orchestration_requirements::scenario_running::run_scenario;
use proptest::prelude::*;

use crate::support::error_description::describe;
use crate::support::requirements::bound_features::{
    RUN_AGENT_FEATURE, load_bound_rules,
};
use crate::support::requirements::runners_steps::list_runner_steps;
use crate::support::requirements::runners_world::RunnersWorld;
use crate::support::requirements::scenario_variation::{
    distinct_values, vary_named_scenario,
};
use crate::support::requirements::task_place_steps::{
    SANDBOX_LABEL, THIS_COMPUTER_LABEL,
};

const PROPERTY_CASES: u32 = 1;
const LOG_LINE_PATTERN: &str = "[a-z]{4,9} [a-z]{4,9}";
const SOURCE_FILE_PATTERN: &str = "src/[a-z]{3,8}\\.rs";
const RUNNER_NAME_PATTERN: &str = "[a-z]{3,8}-[a-z]{2,4}";
const TASK_TITLE_PATTERN: &str = "[A-Z][a-z]{2,8} [a-z]{3,8}";
const STEP_LABEL_PATTERN: &str = "[A-Z][a-z]{3,8}";

pub fn run_varied_scenario(
    scenario_name: &str,
    literals: &[&str],
    replacements: &[String],
) -> Result<(), String> {
    let feature = load_bound_rules(RUN_AGENT_FEATURE)?;
    let varied =
        vary_named_scenario(feature, scenario_name, literals, replacements)?;
    let mut world = RunnersWorld::default();
    run_scenario(&varied, &list_runner_steps(), &mut world).map_err(describe)
}

const TWO_RUNNERS: &[&str] = &[RUNNER_NAME_PATTERN, RUNNER_NAME_PATTERN];
const RUNNER_TASK_STEP: &[&str] =
    &[RUNNER_NAME_PATTERN, TASK_TITLE_PATTERN, STEP_LABEL_PATTERN];
const RUNNER_TWO_TASKS: &[&str] =
    &[RUNNER_NAME_PATTERN, TASK_TITLE_PATTERN, TASK_TITLE_PATTERN];
pub const TWO_RUNNERS_FILE_TASK: &[&str] = &[
    RUNNER_NAME_PATTERN,
    RUNNER_NAME_PATTERN,
    SOURCE_FILE_PATTERN,
    TASK_TITLE_PATTERN,
];
const RUNNER_TASK_STEP_LINE: &[&str] = &[
    RUNNER_NAME_PATTERN,
    TASK_TITLE_PATTERN,
    STEP_LABEL_PATTERN,
    LOG_LINE_PATTERN,
];

fn places_in_any_order() -> impl Strategy<Value = Vec<String>> {
    let labels = [SANDBOX_LABEL, THIS_COMPUTER_LABEL].map(str::to_owned);
    Just(labels.to_vec()).prop_shuffle()
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(PROPERTY_CASES))]

    #[test]
    fn test_pairing_another_runner_property_keeps_every_runner(
        names in distinct_values(TWO_RUNNERS),
    ) {
        let outcome = run_varied_scenario(
            "Pairing another runner keeps the paired ones",
            &["office-pc", "home-pc"],
            &names,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_finished_step_property_is_saved_on_the_server(
        values in distinct_values(RUNNER_TASK_STEP),
    ) {
        let outcome = run_varied_scenario(
            "A finished step is saved on the app server",
            &["office-pc", "Fix login", "Build"],
            &values,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_server_outage_property_every_line_is_saved_once(
        values in distinct_values(RUNNER_TASK_STEP_LINE),
    ) {
        let outcome = run_varied_scenario(
            "What the agent writes meanwhile is saved once",
            &["office-pc", "Fix login", "Build", "tests pass"],
            &values,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_quitting_the_app_property_no_agent_goes_on(
        values in distinct_values(RUNNER_TASK_STEP),
    ) {
        let outcome = run_varied_scenario(
            "No agent goes on after the app was quit",
            &["office-pc", "Fix login", "Test"],
            &values,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_task_place_property_no_runner_takes_another_place(
        names in distinct_values(RUNNER_TWO_TASKS),
        places in places_in_any_order(),
    ) {
        let outcome = run_varied_scenario(
            "A task for the sandbox waits while no runner offers it",
            &[
                "office-pc",
                "Fix login",
                "Write docs",
                SANDBOX_LABEL,
                THIS_COMPUTER_LABEL,
            ],
            &[names, places].concat(),
        );
        prop_assert_eq!(outcome, Ok(()));
    }
}
