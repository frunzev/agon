use orchestration_requirements::requirement_files::load_requirement_feature;
use orchestration_requirements::scenario_running::run_scenario;
use proptest::prelude::*;

use crate::fleet_text::describe;
use crate::runners_steps::{RUNNERS_FEATURE, list_runner_steps};
use crate::runners_world::RunnersWorld;
use crate::scenario_variation::{distinct_values, vary_named_scenario};
use crate::task_place_steps::{DOCKER_LABEL, THIS_COMPUTER_LABEL};

const PROPERTY_CASES: u32 = 1;
const RUNNER_NAME_PATTERN: &str = "[a-z]{3,8}-[a-z]{2,4}";
const TASK_TITLE_PATTERN: &str = "[A-Z][a-z]{2,8} [a-z]{3,8}";
const STEP_LABEL_PATTERN: &str = "[A-Z][a-z]{3,8}";

fn run_varied_scenario(
    scenario_name: &str,
    literals: &[&str],
    replacements: &[String],
) -> Result<(), String> {
    let feature =
        load_requirement_feature(RUNNERS_FEATURE).map_err(describe)?;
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

fn places_in_any_order() -> impl Strategy<Value = Vec<String>> {
    let labels = [DOCKER_LABEL, THIS_COMPUTER_LABEL].map(str::to_owned);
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
    fn test_task_place_property_no_runner_takes_another_place(
        names in distinct_values(RUNNER_TWO_TASKS),
        places in places_in_any_order(),
    ) {
        let outcome = run_varied_scenario(
            "A task for Docker waits while no runner offers Docker",
            &[
                "office-pc",
                "Fix login",
                "Write docs",
                DOCKER_LABEL,
                THIS_COMPUTER_LABEL,
            ],
            &[names, places].concat(),
        );
        prop_assert_eq!(outcome, Ok(()));
    }
}
