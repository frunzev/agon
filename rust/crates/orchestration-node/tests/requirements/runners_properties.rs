use std::collections::{BTreeMap, BTreeSet};

use orchestration_requirements::feature_model::Scenario;
use orchestration_requirements::literal_variation::vary_scenario_literals;
use orchestration_requirements::requirement_files::load_requirement_feature;
use orchestration_requirements::scenario_running::run_scenario;
use proptest::prelude::*;

use crate::fleet_text::describe;
use crate::runners_steps::{RUNNERS_FEATURE, list_runner_steps};
use crate::runners_world::RunnersWorld;

const PROPERTY_CASES: u32 = 4;
const RUNNER_NAME_PATTERN: &str = "[a-z]{3,8}-[a-z]{2,4}";
const TASK_TITLE_PATTERN: &str = "[A-Z][a-z]{2,8} [a-z]{3,8}";
const STEP_LABEL_PATTERN: &str = "[A-Z][a-z]{3,8}";
const FILE_PATH_PATTERN: &str = "[a-z]{2,6}/[a-z]{3,8}\\.rs";
const LOG_TEXT_PATTERN: &str = "[a-z]{3,8} [a-z]{3,8}";

fn find_scenario(scenario_name: &str) -> Result<Scenario, String> {
    let feature =
        load_requirement_feature(RUNNERS_FEATURE).map_err(describe)?;
    for rule in feature.rules {
        for scenario in rule.scenarios {
            if scenario.name == scenario_name {
                return Ok(scenario);
            }
        }
    }
    Err(format!("{RUNNERS_FEATURE} has no scenario {scenario_name}"))
}

fn run_varied_scenario(
    scenario_name: &str,
    literals: &[&str],
    replacements: &[String],
) -> Result<(), String> {
    let mut replacement_map = BTreeMap::new();
    for (literal, replacement) in literals.iter().zip(replacements) {
        replacement_map.insert((*literal).to_owned(), replacement.clone());
    }
    let scenario = find_scenario(scenario_name)?;
    let varied = vary_scenario_literals(&scenario, &replacement_map)
        .map_err(describe)?;
    let mut world = RunnersWorld::default();
    run_scenario(&varied, &list_runner_steps(), &mut world).map_err(describe)
}

fn are_distinct(values: &[String]) -> bool {
    let distinct: BTreeSet<String> =
        values.iter().map(|value| value.to_lowercase()).collect();
    distinct.len() == values.len()
}

fn distinct_values(
    patterns: &'static [&'static str],
) -> impl Strategy<Value = Vec<String>> {
    let strategies: Vec<&'static str> = patterns.to_vec();
    strategies
        .prop_filter("the values are distinct", |values| are_distinct(values))
}

const TWO_RUNNERS: &[&str] = &[RUNNER_NAME_PATTERN, RUNNER_NAME_PATTERN];
const TWO_RUNNERS_TWO_TASKS: &[&str] = &[
    RUNNER_NAME_PATTERN,
    RUNNER_NAME_PATTERN,
    TASK_TITLE_PATTERN,
    TASK_TITLE_PATTERN,
];
const RUNNER_TASK_STEP: &[&str] =
    &[RUNNER_NAME_PATTERN, TASK_TITLE_PATTERN, STEP_LABEL_PATTERN];
const RUNNER_TASK_LOG: &[&str] =
    &[RUNNER_NAME_PATTERN, TASK_TITLE_PATTERN, LOG_TEXT_PATTERN];
const TWO_RUNNERS_TASK_TWO_STEPS: &[&str] = &[
    RUNNER_NAME_PATTERN,
    RUNNER_NAME_PATTERN,
    TASK_TITLE_PATTERN,
    STEP_LABEL_PATTERN,
    STEP_LABEL_PATTERN,
];
const TWO_RUNNERS_TASK_PATH: &[&str] = &[
    RUNNER_NAME_PATTERN,
    RUNNER_NAME_PATTERN,
    TASK_TITLE_PATTERN,
    FILE_PATH_PATTERN,
];
const TWO_RUNNERS_TASK_STEP: &[&str] = &[
    RUNNER_NAME_PATTERN,
    RUNNER_NAME_PATTERN,
    TASK_TITLE_PATTERN,
    STEP_LABEL_PATTERN,
];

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
    fn test_two_tasks_on_two_runners_property_run_together(
        values in distinct_values(TWO_RUNNERS_TWO_TASKS),
    ) {
        let outcome = run_varied_scenario(
            "Two tasks run at the same time on two runners",
            &["office-pc", "home-pc", "Fix login", "Write docs"],
            &values,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_busy_runner_property_never_holds_back_a_task(
        values in distinct_values(TWO_RUNNERS_TWO_TASKS),
    ) {
        let outcome = run_varied_scenario(
            "A busy runner does not hold back a new task",
            &["office-pc", "home-pc", "Fix login", "Write docs"],
            &values,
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
    fn test_agent_log_property_is_saved_as_it_works(
        values in distinct_values(RUNNER_TASK_LOG),
    ) {
        let outcome = run_varied_scenario(
            "An agent's log is saved on the app server as it works",
            &["office-pc", "Fix login", "tests pass"],
            &values,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_dead_runner_step_property_moves_to_another_runner(
        values in distinct_values(TWO_RUNNERS_TASK_TWO_STEPS),
    ) {
        let outcome = run_varied_scenario(
            "A dead runner's unfinished step moves to another runner",
            &["office-pc", "home-pc", "Fix login", "Build", "Test"],
            &values,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_continued_agent_property_starts_with_earlier_change(
        values in distinct_values(TWO_RUNNERS_TASK_PATH),
    ) {
        let outcome = run_varied_scenario(
            "The agent continues from the work it already did",
            &["office-pc", "home-pc", "Fix login", "src/login.rs"],
            &values,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_tied_step_property_moves_off_the_dead_runner(
        values in distinct_values(TWO_RUNNERS_TASK_STEP),
    ) {
        let outcome = run_varied_scenario(
            "A step tied to the dead runner also moves",
            &["office-pc", "home-pc", "Fix login", "Fix"],
            &values,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_waiting_work_property_goes_to_a_later_runner(
        values in distinct_values(TWO_RUNNERS_TASK_STEP),
    ) {
        let outcome = run_varied_scenario(
            "Work waits for a runner when none is left",
            &["office-pc", "home-pc", "Fix login", "Test"],
            &values,
        );
        prop_assert_eq!(outcome, Ok(()));
    }
}
