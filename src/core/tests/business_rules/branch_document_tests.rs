use orchestration_core::workflow::StepKind;
use orchestration_core::workflow_document::render_workflow_document;
use proptest::prelude::*;

use crate::branching_strategies::{branching_plan, build_branching_workflow};

proptest! {
    #[test]
    fn test_render_workflow_document_property_covers_outcomes_and_kinds(
        plan in branching_plan(),
        chosen in any::<prop::sample::Index>(),
    ) {
        let workflow = build_branching_workflow(&plan);
        let index = chosen.index(workflow.connections.len().max(1));
        prop_assume!(index < workflow.connections.len());
        let mut renamed = workflow.clone();
        renamed.connections[index].condition = Some("renamed".to_owned());
        let mut relimited = workflow.clone();
        let changed_limit = workflow.connections[index]
            .round_limit
            .map_or(Some(1), |limit| Some(limit % 10 + 1));
        relimited.connections[index].round_limit = changed_limit;
        relimited.connections[index].condition =
            Some("limited".to_owned());
        let mut rekinded = workflow.clone();
        let flipped_kind = match rekinded.agents[0].step_kind {
            StepKind::Agent => StepKind::Person,
            StepKind::Person => StepKind::Agent,
        };
        rekinded.agents[0].step_kind = flipped_kind;

        let original = render_workflow_document(&workflow);

        prop_assert_ne!(&original, &render_workflow_document(&renamed));
        prop_assert_ne!(&original, &render_workflow_document(&relimited));
        prop_assert_ne!(&original, &render_workflow_document(&rekinded));
    }
}
