use agon_modules::tasks::{RunStep, StepStatus};
use proptest::prelude::*;

use crate::core_rules_properties::loop_round_support::run_until_loop_source;
use crate::core_rules_properties::loop_support::{
    LOOP_OUTCOME, loop_plan, step_name,
};
use crate::support::business_rules::routing_fixtures::finish_step;

const UNLINKED_STEP: &str = "unlinked";

proptest! {
    #[test]
    fn test_reset_for_round_property_steps_without_an_agent_are_kept(
        plan in loop_plan(),
        status in prop_oneof![Just(StepStatus::Done), Just(StepStatus::Skipped)],
    ) {
        let (workflow, mut run) = run_until_loop_source(plan);
        let unlinked_step = RunStep {
            name: UNLINKED_STEP.to_owned(),
            agent_id: None,
            status,
            ..run.steps[0].clone()
        };
        run.steps.push(unlinked_step.clone());

        let source = step_name(plan.source);
        let looped = finish_step(&run, &workflow, &source, Some(LOOP_OUTCOME));

        prop_assert_eq!(looped.loop_rounds.len(), 1);
        prop_assert_eq!(looped.steps.last(), Some(&unlinked_step));
    }
}
