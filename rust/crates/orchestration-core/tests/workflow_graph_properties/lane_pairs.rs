use orchestration_core::identifiers::WorkflowAgentId;
use orchestration_core::workflow::Workflow;

use crate::workflow_graph_properties::fork_reading::{
    is_leaf_lane, list_lane_rows,
};
use crate::workflow_graph_properties::layout_reading::{
    StepIds, is_same_coordinate, list_lanes,
};

pub type LanePair = (StepIds, StepIds);

pub fn list_ordered_lane_pairs(
    workflow: &Workflow,
    fork_ids: &[WorkflowAgentId],
) -> Vec<LanePair> {
    let mut lane_pairs = Vec::new();
    for fork_id in fork_ids {
        let lanes = list_lanes(workflow, *fork_id);
        for i in 0..lanes.len() {
            for j in (i + 1)..lanes.len() {
                lane_pairs.push((lanes[i].clone(), lanes[j].clone()));
            }
        }
    }
    lane_pairs
}

pub fn are_leaf_lanes_on_one_centre(
    workflow: &Workflow,
    fork_ids: &[WorkflowAgentId],
) -> bool {
    for fork_id in fork_ids {
        for lane in list_lanes(workflow, *fork_id) {
            if !is_leaf_lane(workflow, &lane) {
                continue;
            }
            let lane_rows = list_lane_rows(workflow, &lane);
            for neighbours in lane_rows.windows(2) {
                let first_centre = neighbours[0].centre;
                let second_centre = neighbours[1].centre;
                if !is_same_coordinate(first_centre, second_centre) {
                    return false;
                }
            }
        }
    }
    true
}
