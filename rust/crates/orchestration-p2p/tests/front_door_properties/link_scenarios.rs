use orchestration_requirements::scenario_running::StepDefinition;
use proptest::prelude::*;

use crate::kept_home_steps::KEPT_HOME_STEPS;
use crate::link_world::LinkWorld;
use crate::machine_scenarios::{
    any_machine_names, run_scenarios, written_names,
};
use crate::meeting_steps::MEETING_STEPS;
use crate::privacy_steps::PRIVACY_STEPS;

const LINK_TAG: &str = "@link";
const SCENARIO_CASES: u32 = 3;

fn list_steps() -> Vec<StepDefinition<LinkWorld>> {
    let mut steps = Vec::new();
    for table in [MEETING_STEPS, KEPT_HOME_STEPS, PRIVACY_STEPS] {
        for step in table {
            steps.push(StepDefinition {
                pattern: step.pattern,
                handler: step.handler,
            });
        }
    }
    steps
}

#[test]
fn link_scenarios_pass() -> Result<(), String> {
    run_scenarios(LINK_TAG, &list_steps(), &written_names())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(SCENARIO_CASES))]

    #[test]
    fn test_link_scenarios_property_pass_for_any_machines(
        names in any_machine_names(),
    ) {
        let outcome = run_scenarios(LINK_TAG, &list_steps(), &names);

        prop_assert_eq!(outcome, Ok(()));
    }
}
