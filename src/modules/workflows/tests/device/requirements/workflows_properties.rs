use orchestration_requirements::scenario_running::run_scenario;
use proptest::prelude::*;

use crate::device::requirements::workflows_steps::list_workflow_steps;
use crate::support::error_description::describe;
use crate::support::requirements::bound_features::{
    WORKFLOWS_FEATURE, load_bound_rules,
};
use crate::support::requirements::communication_properties::{
    PROPERTY_CASES, WORKSPACE_PATTERN,
};
use crate::support::requirements::scenario_variation::{
    distinct_values, vary_named_scenario,
};
use crate::support::requirements::workflow_round_steps::{
    allow_sending_back, count_rounds, send_back_every_time,
};
use crate::support::requirements::workflows_world::WorkflowsWorld;

const LABEL_PATTERN: &str = "[A-Z][a-z]{3,8}";
const NO_SHRINKING: u32 = 0;

const FOUR_LABELS: &[&str] =
    &[LABEL_PATTERN, LABEL_PATTERN, LABEL_PATTERN, LABEL_PATTERN];
const LABEL_TWO_WORKSPACES: &[&str] =
    &[LABEL_PATTERN, WORKSPACE_PATTERN, WORKSPACE_PATTERN];
const THREE_LABELS: &[&str] = &[LABEL_PATTERN, LABEL_PATTERN, LABEL_PATTERN];
const TWO_LABELS: &[&str] = &[LABEL_PATTERN, LABEL_PATTERN];

fn run_varied_scenario(
    scenario_name: &str,
    literals: &[&str],
    replacements: &[String],
) -> Result<(), String> {
    let feature = load_bound_rules(WORKFLOWS_FEATURE)?;
    let varied =
        vary_named_scenario(feature, scenario_name, literals, replacements)?;
    let mut world = WorkflowsWorld::default();
    run_scenario(&varied, &list_workflow_steps(), &mut world).map_err(describe)
}

fn count_rounds_until_the_limit(round_limit: u64) -> Result<u64, String> {
    let mut world = WorkflowsWorld::default();
    allow_sending_back(
        &mut world,
        "Release",
        ["review", "write"],
        round_limit,
    )?;
    world.start_run("Release")?;
    send_back_every_time(&mut world, "review")?;
    count_rounds(&mut world, "Release", "write")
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
            "A workflow whose steps loop back without a limit is refused",
            &["Test", "Build"],
            &values,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_signed_workflow_property_unsigned_steps_never_run(
        values in distinct_values(THREE_LABELS),
    ) {
        let outcome = run_varied_scenario(
            "A task started after a change runs the signed version",
            &["Release", "Build", "Ship"],
            &values,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_changed_workflow_property_waits_on_approvals(
        values in distinct_values(THREE_LABELS),
    ) {
        let outcome = run_varied_scenario(
            "Changing a signed workflow asks for the user's signature",
            &["Release", "Build", "Ship"],
            &values,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_answered_step_property_only_the_chosen_step_comes_next(
        values in distinct_values(FOUR_LABELS),
    ) {
        let outcome = run_varied_scenario(
            "The answer decides which step comes next",
            &["approve", "Release", "ship", "fix"],
            &values,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_sent_back_step_property_runs_once_more_than_its_limit(
        round_limit in 1_u64..=5,
    ) {
        let round_count = count_rounds_until_the_limit(round_limit);
        prop_assert_eq!(round_count, Ok(round_limit + 1));
    }

    #[test]
    fn test_step_limits_property_any_new_site_needs_a_signature(
        site in "[a-z]{1,8}\\.[a-z]{2,4}",
    ) {
        let outcome = run_varied_scenario(
            "A new site for a step waits for the user's signature",
            &["huggingface.co"],
            &[site],
        );
        prop_assert_eq!(outcome, Ok(()));
    }
}
