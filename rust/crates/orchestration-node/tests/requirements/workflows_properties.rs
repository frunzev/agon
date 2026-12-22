use orchestration_requirements::requirement_files::load_requirement_feature;
use orchestration_requirements::scenario_running::run_scenario;
use proptest::prelude::*;

use crate::communication_properties::{
    MACHINE_PATTERN, PROPERTY_CASES, WORKSPACE_PATTERN,
};
use crate::fleet_text::describe;
use crate::scenario_variation::{distinct_values, vary_named_scenario};
use crate::workflows_steps::{WORKFLOWS_FEATURE, list_workflow_steps};
use crate::workflows_world::WorkflowsWorld;

const LABEL_PATTERN: &str = "[A-Z][a-z]{3,8}";
const AGENT_PATTERN: &str = "[a-z]{3,8}";
const RUNNER_LABEL_PATTERN: &str = "[a-z]{3,6}";
const PLAN_PATTERN: &str = "[a-z]{3,8} [0-9]\\.[0-9]";
const CLAUDE_CODE_LITERAL: &str = "Claude Code";
const CODEX_LITERAL: &str = "Codex";
const NO_SHRINKING: u32 = 0;

const FOUR_LABELS: &[&str] =
    &[LABEL_PATTERN, LABEL_PATTERN, LABEL_PATTERN, LABEL_PATTERN];
const LABEL_TWO_WORKSPACES: &[&str] =
    &[LABEL_PATTERN, WORKSPACE_PATTERN, WORKSPACE_PATTERN];
const TWO_LABELS: &[&str] = &[LABEL_PATTERN, LABEL_PATTERN];
const LABEL_TWO_AGENTS_TWO_RUNNERS: &[&str] = &[
    LABEL_PATTERN,
    AGENT_PATTERN,
    AGENT_PATTERN,
    MACHINE_PATTERN,
    MACHINE_PATTERN,
];
const AGENT_LABEL_RUNNER_LABEL_RUNNER: &[&str] = &[
    AGENT_PATTERN,
    LABEL_PATTERN,
    RUNNER_LABEL_PATTERN,
    MACHINE_PATTERN,
];
const TWO_AGENTS_TWO_RUNNERS_LABEL_PLAN: &[&str] = &[
    AGENT_PATTERN,
    MACHINE_PATTERN,
    AGENT_PATTERN,
    MACHINE_PATTERN,
    LABEL_PATTERN,
    PLAN_PATTERN,
];

fn run_varied_scenario(
    scenario_name: &str,
    literals: &[&str],
    replacements: &[String],
) -> Result<(), String> {
    let feature =
        load_requirement_feature(WORKFLOWS_FEATURE).map_err(describe)?;
    let varied =
        vary_named_scenario(feature, scenario_name, literals, replacements)?;
    let mut world = WorkflowsWorld::default();
    run_scenario(&varied, &list_workflow_steps(), &mut world).map_err(describe)
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: PROPERTY_CASES,
        max_shrink_iters: NO_SHRINKING,
        ..ProptestConfig::default()
    })]

    #[test]
    fn test_created_workflow_property_keeps_its_steps_in_order(
        values in distinct_values(FOUR_LABELS),
    ) {
        let outcome = run_varied_scenario(
            "A created workflow is saved with its steps in order",
            &["Release", "Build", "Test", "Ship"],
            &values,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_workflow_for_every_workspace_property_is_in_each(
        values in distinct_values(LABEL_TWO_WORKSPACES),
    ) {
        let outcome = run_varied_scenario(
            "A created workflow is available in every workspace",
            &["Release", "acme", "personal"],
            &values,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_limited_workflow_property_is_only_in_its_workspace(
        values in distinct_values(LABEL_TWO_WORKSPACES),
    ) {
        let outcome = run_varied_scenario(
            "A workflow limited to one workspace is only available there",
            &["Release", "acme", "personal"],
            &values,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_looping_workflow_property_is_refused_and_not_saved(
        values in distinct_values(TWO_LABELS),
    ) {
        let outcome = run_varied_scenario(
            "A workflow whose steps loop back is refused",
            &["Test", "Build"],
            &values,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_agents_of_different_kinds_property_run_on_their_runners(
        values in distinct_values(LABEL_TWO_AGENTS_TWO_RUNNERS),
        is_kind_swapped in any::<bool>(),
    ) {
        let mut literals =
            vec!["Review", "writer", "reviewer", "office-pc", "home-pc"];
        let mut replacements = values;
        if is_kind_swapped {
            literals.extend([CLAUDE_CODE_LITERAL, CODEX_LITERAL]);
            replacements.extend([
                CODEX_LITERAL.to_owned(),
                CLAUDE_CODE_LITERAL.to_owned(),
            ]);
        }
        let outcome = run_varied_scenario(
            "Agents of different kinds run on different runners",
            &literals,
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_agent_needing_a_label_property_runs_where_it_is_offered(
        values in distinct_values(AGENT_LABEL_RUNNER_LABEL_RUNNER),
    ) {
        let outcome = run_varied_scenario(
            "An agent that needs a label runs only on a runner with it",
            &["trainer", "Train", "gpu", "gpu-box"],
            &values,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_next_agent_property_gets_the_result_from_another_runner(
        values in distinct_values(TWO_AGENTS_TWO_RUNNERS_LABEL_PLAN),
    ) {
        let outcome = run_varied_scenario(
            "The next agent gets the result made on another runner",
            &[
                "planner",
                "office-pc",
                "ios-builder",
                "mac-mini",
                "Release",
                "ship 2.1",
            ],
            &values,
        );
        prop_assert_eq!(outcome, Ok(()));
    }
}
