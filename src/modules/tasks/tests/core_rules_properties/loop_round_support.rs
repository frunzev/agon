use agon_modules::tasks::{LoopRounds, Run};
use agon_modules::workflows::Workflow;
use proptest::collection::vec;
use proptest::prelude::*;

use crate::core_rules_properties::loop_support::{
    LoopPlan, build_loop_workflow, step_name,
};
use crate::support::business_rules::routing_fixtures::{
    finish_step, fresh_run,
};

const MOST_EXTRA_LOOPS: usize = 3;

#[derive(Clone, Copy, Debug)]
pub struct ExtraLoopShape {
    pub source_pattern: &'static str,
    pub target_pattern: &'static str,
    pub round_ceiling: u32,
}

pub fn extra_loop_rounds(
    shape: ExtraLoopShape,
) -> impl Strategy<Value = Vec<LoopRounds>> {
    let entry = (
        shape.source_pattern,
        shape.target_pattern,
        0..shape.round_ceiling,
    );
    vec(entry, 0..MOST_EXTRA_LOOPS).prop_map(|entries| {
        let mut loop_rounds = Vec::new();
        for (from, to, rounds) in entries {
            loop_rounds.push(LoopRounds { from, to, rounds });
        }
        loop_rounds
    })
}

pub fn run_until_loop_source(plan: LoopPlan) -> (Workflow, Run) {
    let workflow = build_loop_workflow(plan);
    let mut run = fresh_run(&workflow);
    for number in 0..plan.source {
        run = finish_step(&run, &workflow, &step_name(number), None);
    }
    (workflow, run)
}
