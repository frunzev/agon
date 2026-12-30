use std::collections::BTreeMap;

use orchestration_requirements::literal_variation::vary_scenario_literals;
use orchestration_requirements::requirement_files::load_requirement_feature;
use orchestration_requirements::scenario_running::run_scenario;
use proptest::prelude::*;

use super::main_agent_steps::list_main_agent_steps;
use crate::support::error_description::describe;
use crate::support::requirements::bound_features::MAIN_AGENT_FEATURE;
use crate::support::requirements::communication_properties::PROPERTY_CASES;
use crate::support::requirements::main_agent_workspace_steps::OTHER_TASKS_REQUEST_OPENING;
use crate::support::requirements::main_agent_world::MainAgentWorld;
use crate::support::requirements::scenario_variation::distinct_values;

const TITLE_PATTERN: &str = "[A-Z][a-z]{3,8} [a-z]{3,8}";
const TWO_TITLES: &[&str] = &[TITLE_PATTERN, TITLE_PATTERN];
const WORKSPACE_PATTERN: &str = "[a-z]{4,10}";
const ONE_WORKSPACE: &[&str] = &[WORKSPACE_PATTERN];
const TWO_TITLES_AND_A_WORKSPACE: &[&str] =
    &[TITLE_PATTERN, TITLE_PATTERN, WORKSPACE_PATTERN];
const TWO_NAMES: &[&str] = &[WORKSPACE_PATTERN, WORKSPACE_PATTERN];
const RENAMES: [(&str, &str); 2] = [("api", "backend"), ("acme", "acme-inc")];
const NO_SHRINKING: u32 = 0;

fn run_varied_example(
    scenario_name: &str,
    example_number: usize,
    replacements: &[(String, String)],
) -> Result<(), String> {
    let feature =
        load_requirement_feature(MAIN_AGENT_FEATURE).map_err(describe)?;
    let scenarios = feature.rules.into_iter().flat_map(|rule| rule.scenarios);
    let mut examples =
        scenarios.filter(|scenario| scenario.name.starts_with(scenario_name));
    let scenario = examples
        .nth(example_number)
        .ok_or_else(|| format!("{scenario_name} has too few examples"))?;

    let replacement_map: BTreeMap<String, String> =
        replacements.iter().cloned().collect();
    let varied = vary_scenario_literals(&scenario, &replacement_map)
        .map_err(describe)?;
    let mut world = MainAgentWorld::default();
    run_scenario(&varied, &list_main_agent_steps(), &mut world)
        .map_err(describe)
}

fn replace(literal: &str, replacement: &str) -> (String, String) {
    (literal.to_owned(), replacement.to_owned())
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: PROPERTY_CASES,
        max_shrink_iters: NO_SHRINKING,
        ..ProptestConfig::default()
    })]

    #[test]
    fn test_task_answer_property_changes_nothing_it_asks_for(
        values in distinct_values(TWO_TITLES),
    ) {
        let outcome = run_varied_example(
            "Agon changes nothing the user did not ask for",
            0,
            &[
                replace("Fix login", &values[0]),
                replace("Nightly check", &values[1]),
            ],
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_rename_requested_property_any_new_name_replaces_the_old_one(
        example_number in 0..RENAMES.len(),
        values in distinct_values(TWO_NAMES),
    ) {
        let (name, new_name) = RENAMES[example_number];
        let outcome = run_varied_example(
            "Agon renames a project or a workspace",
            example_number,
            &[
                replace(name, &values[0]),
                replace(new_name, &values[1]),
                replace(
                    &format!("rename {name} to {new_name}"),
                    &format!("rename {} to {}", values[0], values[1]),
                ),
            ],
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_ask_for_outside_work_property_no_foreign_workspace_answers(
        values in distinct_values(ONE_WORKSPACE),
    ) {
        let outcome = run_varied_example(
            "Agon reaches no workspace the user is not in",
            0,
            &[
                replace("other", &values[0]),
                replace(
                    "show the tasks of other",
                    &format!("{OTHER_TASKS_REQUEST_OPENING}{}", values[0]),
                ),
            ],
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_ask_what_is_running_property_names_the_work_of_any_workspace(
        values in distinct_values(TWO_TITLES_AND_A_WORKSPACE),
    ) {
        let outcome = run_varied_example(
            "Agon answers about the work of every workspace",
            0,
            &[
                replace("Fix login", &values[0]),
                replace("Write docs", &values[1]),
                replace("acme", &values[2]),
            ],
        );
        prop_assert_eq!(outcome, Ok(()));
    }
}
