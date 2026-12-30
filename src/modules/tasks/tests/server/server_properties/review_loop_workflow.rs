use agon_modules::workflows::{StepKind, Workflow};

use crate::support::server_properties::branching_fixtures::branching_workflow;

const DRAFT_STEP: (&str, StepKind) = ("draft", StepKind::Agent);
const SHIP_STEP: (&str, StepKind) = ("ship", StepKind::Agent);
const APPROVED_OUTCOME: &str = "approved";
const CHANGES_OUTCOME: &str = "changes";

pub fn review_loop_workflow(
    checking_step: (&str, StepKind),
    round_limit: u32,
) -> Workflow {
    branching_workflow(
        &[DRAFT_STEP, checking_step, SHIP_STEP],
        &[
            (0, 1, None, None),
            (1, 2, Some(APPROVED_OUTCOME), None),
            (1, 0, Some(CHANGES_OUTCOME), Some(round_limit)),
        ],
    )
}
