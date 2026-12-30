use agon_modules::workflows::{
    AgentConnection, StepKind, Workflow, lay_out_workflow,
};
use proptest::prelude::*;

use crate::design_workflow::workflow_graph_properties::fork_reading::{
    are_lanes_apart, is_lane_left_of, is_leaf_lane, list_fork_ids,
    list_nested_fork_ids,
};
use crate::design_workflow::workflow_graph_properties::lane_pairs::{
    are_leaf_lanes_on_one_centre, list_ordered_lane_pairs,
};
use crate::support::business_rules::branching_strategies::shuffled_fork_workflow;
use crate::support::business_rules::routing_fixtures::{
    connect, routing_agent, routing_workflow,
};
use crate::support::business_rules::workflow_strategies::workflow_from_parts;
use crate::workflow_graph_properties::layout_reading::{
    StepIds, find_row_index, hostile_workflow, list_branch_heads, list_rows,
    measure_count, read_column,
};

const SHARED_OUTCOME: &str = "shared";
const OWN_OUTCOME: &str = "own";
const LARGEST_EXTRA_STEPS: u128 = 4;
const FIRST_EXTRA_STEP: u128 = 5;
const EXTRA_STEP_PARENT_OFFSET: u128 = 3;

fn count_agents(workflow: &Workflow) -> u128 {
    let mut agent_count = 0;
    for _ in &workflow.agents {
        agent_count += 1;
    }
    agent_count
}

fn list_sink_positions(workflow: &Workflow) -> Vec<usize> {
    let mut sinks = Vec::new();
    for (position, agent) in workflow.agents.iter().enumerate() {
        let has_output = workflow
            .connections
            .iter()
            .any(|connection| connection.from == agent.id);
        if !has_output {
            sinks.push(position);
        }
    }
    sinks
}

fn extend_a_sink(workflow: &Workflow, pick: prop::sample::Index) -> Workflow {
    let sinks = list_sink_positions(workflow);
    let sink_id = workflow.agents[sinks[pick.index(sinks.len())]].id;
    let extension = routing_agent(count_agents(workflow), StepKind::Agent);
    let mut connections = workflow.connections.clone();
    connections.push(AgentConnection::plain(sink_id, extension.id));
    let mut agents = workflow.agents.clone();
    agents.push(extension);
    workflow_from_parts(agents, connections)
}

fn without_heads(workflow: &Workflow, lane: &StepIds) -> StepIds {
    let mut deep_steps = lane.clone();
    for fork in &workflow.agents {
        for head in list_branch_heads(workflow, fork.id) {
            deep_steps.remove(&head);
        }
    }
    deep_steps
}

fn has_fork_inside(workflow: &Workflow, lane: &StepIds) -> bool {
    !is_leaf_lane(workflow, lane)
}

fn forks_sharing_a_branch(extra_steps: u128) -> Workflow {
    let mut connections = vec![
        connect(0, 2, Some(SHARED_OUTCOME), None),
        connect(0, 3, Some(OWN_OUTCOME), None),
        connect(1, 2, Some(SHARED_OUTCOME), None),
        connect(1, 4, Some(OWN_OUTCOME), None),
    ];
    let end = FIRST_EXTRA_STEP + extra_steps;
    for number in FIRST_EXTRA_STEP..end {
        let parent = number - EXTRA_STEP_PARENT_OFFSET;
        connections.push(connect(parent, number, None, None));
    }
    routing_workflow(end, connections)
}

proptest! {
    #[test]
    fn test_list_reachable_steps_property_deep_steps_stay_in_their_lane(
        workflow in shuffled_fork_workflow(),
    ) {
        let laid_out = lay_out_workflow(&workflow);

        let fork_ids = list_fork_ids(&laid_out);
        for (first, second) in list_ordered_lane_pairs(&laid_out, &fork_ids) {
            let deep_first = without_heads(&laid_out, &first);
            let deep_second = without_heads(&laid_out, &second);
            let is_first_left =
                is_lane_left_of(&laid_out, &deep_first, &second);
            let is_second_right =
                is_lane_left_of(&laid_out, &first, &deep_second);
            prop_assert!(is_first_left);
            prop_assert!(is_second_right);
        }
    }

    #[test]
    fn test_list_reachable_steps_property_lanes_with_forks_keep_apart(
        workflow in shuffled_fork_workflow(),
    ) {
        let laid_out = lay_out_workflow(&workflow);

        let fork_ids = list_fork_ids(&laid_out);
        for (first, second) in list_ordered_lane_pairs(&laid_out, &fork_ids) {
            let has_a_fork = has_fork_inside(&laid_out, &first)
                || has_fork_inside(&laid_out, &second);
            if !has_a_fork {
                continue;
            }
            prop_assert!(are_lanes_apart(&laid_out, &first, &second));
        }
    }

    #[test]
    fn test_list_reachable_steps_property_an_extended_branch_keeps_its_lane(
        workflow in shuffled_fork_workflow(),
        pick in any::<prop::sample::Index>(),
    ) {
        let extended = lay_out_workflow(&extend_a_sink(&workflow, pick));

        let fork_ids = list_fork_ids(&extended);
        for (first, second) in list_ordered_lane_pairs(&extended, &fork_ids) {
            prop_assert!(is_lane_left_of(&extended, &first, &second));
        }
    }

    #[test]
    fn test_find_innermost_lane_property_inner_lanes_keep_apart(
        workflow in shuffled_fork_workflow(),
    ) {
        let laid_out = lay_out_workflow(&workflow);

        let fork_ids = list_nested_fork_ids(&laid_out);
        for (first, second) in list_ordered_lane_pairs(&laid_out, &fork_ids) {
            prop_assert!(is_lane_left_of(&laid_out, &first, &second));
        }
    }

    #[test]
    fn test_find_innermost_lane_property_inner_leaf_lanes_keep_one_centre(
        workflow in shuffled_fork_workflow(),
    ) {
        let laid_out = lay_out_workflow(&workflow);

        let fork_ids = list_nested_fork_ids(&laid_out);
        prop_assert!(are_leaf_lanes_on_one_centre(&laid_out, &fork_ids));
    }

    #[test]
    fn test_find_innermost_lane_property_a_shared_branch_never_overlaps(
        extra_steps in 0..=LARGEST_EXTRA_STEPS,
        shuffled_agents in
            Just(forks_sharing_a_branch(LARGEST_EXTRA_STEPS).agents)
                .prop_shuffle(),
    ) {
        let workflow = forks_sharing_a_branch(extra_steps);
        let kept_agents: Vec<_> = shuffled_agents
            .into_iter()
            .filter(|agent| workflow.agents.contains(agent))
            .collect();
        let shuffled = workflow_from_parts(kept_agents, workflow.connections);

        let laid_out = lay_out_workflow(&shuffled);

        let rows = list_rows(&laid_out);
        let agent_count = measure_count(laid_out.agents.len());
        for row in &rows {
            for neighbours in row.windows(2) {
                let gap =
                    read_column(neighbours[1]) - read_column(neighbours[0]);
                prop_assert!(gap >= 1.0, "{gap}");
            }
        }
        for agent in &laid_out.agents {
            prop_assert!(find_row_index(&rows, agent.id).is_some());
            prop_assert!(read_column(agent) + 1.0 <= agent_count);
        }
    }

    #[test]
    fn test_find_innermost_lane_property_hostile_lanes_stay_on_the_canvas(
        workflow in hostile_workflow(),
    ) {
        let laid_out = lay_out_workflow(&workflow);

        for agent in &laid_out.agents {
            prop_assert!(agent.position.horizontal >= 0.0);
            prop_assert!(agent.position.vertical >= 0.0);
            prop_assert!(agent.position.horizontal.is_finite());
        }
    }
}
