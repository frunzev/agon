use agon_modules::workflows::Workflow;

use crate::design_workflow::fork_lane_layout_properties::dag_strategies::FIRST_LANE_HEAD;
use crate::design_workflow::fork_lane_layout_properties::side_chain_families::{
    list_chain, share_one_column,
};

pub fn do_both_lanes_keep_their_columns(
    laid_out: &Workflow,
    lane_length: u128,
) -> bool {
    let left_lane = list_chain(FIRST_LANE_HEAD, lane_length);
    let right_lane = list_chain(FIRST_LANE_HEAD + lane_length, lane_length);
    let does_left_keep = share_one_column(laid_out, &left_lane);
    let does_right_keep = share_one_column(laid_out, &right_lane);
    does_left_keep && does_right_keep
}
