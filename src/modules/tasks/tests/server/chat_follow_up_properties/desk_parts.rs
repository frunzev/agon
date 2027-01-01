use agon_modules::tasks::{Run, RunAssignment};
use agon_modules::workflows::{StepKind, Workflow};
use proptest::option;
use proptest::prelude::*;

use crate::server::server_properties::review_loop_workflow::review_loop_workflow;
use crate::support::server_properties::branching_fixtures::find_step;
use crate::support::server_properties::workflow_fixtures::{
    chain_workflow, workflow_with_connections,
};

const MOST_COMPUTERS: usize = 2;
const MOST_STEPS_AT_WORK: usize = 4;
const MOST_STEPS: usize = 3;
pub const REVIEW_STEP: &str = "review";
pub const REPEATED_ROUNDS: u32 = 2;

#[derive(Clone, Copy, Debug)]
pub enum DeskMove {
    Claim { computer: usize },
    GoOn { position: usize },
    Fail { position: usize },
    Stop,
    Write { reader: Option<usize> },
}

pub fn desk_move_strategy() -> impl Strategy<Value = DeskMove> {
    prop_oneof![
        4 => (0..MOST_COMPUTERS)
            .prop_map(|computer| DeskMove::Claim { computer }),
        6 => (0..MOST_STEPS_AT_WORK)
            .prop_map(|position| DeskMove::GoOn { position }),
        1 => (0..MOST_STEPS_AT_WORK)
            .prop_map(|position| DeskMove::Fail { position }),
        2 => Just(DeskMove::Stop),
        3 => option::of(0..MOST_STEPS_AT_WORK)
            .prop_map(|reader| DeskMove::Write { reader }),
    ]
}

#[derive(Clone, Copy, Debug)]
pub enum WorkStage {
    Claimed,
    Begun,
    Talking,
}

#[derive(Clone, Debug)]
pub struct StepAtWork {
    pub assignment: RunAssignment,
    pub computer: usize,
    pub stage: WorkStage,
}

#[derive(Debug)]
pub struct Talk {
    pub session: String,
    pub computer: usize,
    pub heard_messages: usize,
}

fn parallel_workflow(branch_count: usize) -> Workflow {
    let mut connections = Vec::new();
    for position in 1..=branch_count {
        connections.push((0, position));
    }
    workflow_with_connections(branch_count + 1, &connections)
}

pub fn desk_workflow_strategy() -> impl Strategy<Value = Workflow> {
    let review_step = (REVIEW_STEP, StepKind::Agent);
    prop_oneof![
        (1..=MOST_STEPS).prop_map(chain_workflow),
        (2..=MOST_STEPS).prop_map(parallel_workflow),
        Just(review_loop_workflow(review_step, REPEATED_ROUNDS)),
    ]
}

pub fn count_messages_for(
    written_to: &[Option<String>],
    step_name: &str,
) -> usize {
    let readers = written_to.iter().flatten();
    let for_others = readers.filter(|reader| *reader != step_name);
    written_to.len() - for_others.count()
}

pub fn check_every_message_was_read(run: &Run) -> Result<(), TestCaseError> {
    for message in &run.chat {
        let was_named_step_left_out =
            message.for_step.as_ref().is_some_and(|step_name| {
                find_step(run, step_name).runner.is_none()
            });
        prop_assert!(
            message.read_at.is_some() || was_named_step_left_out,
            "{:?}",
            message
        );
    }
    Ok(())
}
