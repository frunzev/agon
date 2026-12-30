use std::collections::BTreeSet;

use agon_modules::workflows::{
    AgentConnection, WorkflowProblem, validate_workflow,
};
use proptest::collection::vec;
use proptest::prelude::*;

use crate::support::business_rules::routing_fixtures::{
    connect, routing_workflow,
};

const LARGEST_AGENT_COUNT: u128 = 6;
const LARGEST_CONNECTION_COUNT: usize = 10;
const BACK_OUTCOME: &str = "back again";
const LOOP_ROUNDS: u32 = 3;

type DrawnEdges = Vec<(u128, u128)>;

fn drawn_edges(agent_count: u128) -> impl Strategy<Value = DrawnEdges> {
    vec(
        (0..agent_count, 0..agent_count),
        0..=LARGEST_CONNECTION_COUNT,
    )
    .prop_map(|pairs| {
        let mut drawn_pairs = BTreeSet::new();
        pairs
            .into_iter()
            .filter(|(from, to)| {
                from != to && drawn_pairs.insert((*from, *to))
            })
            .collect()
    })
}

fn graph() -> impl Strategy<Value = (u128, DrawnEdges)> {
    (1..=LARGEST_AGENT_COUNT).prop_flat_map(|agent_count| {
        (Just(agent_count), drawn_edges(agent_count))
    })
}

fn has_cycle_by_depth_search(agent_count: u128, edges: &DrawnEdges) -> bool {
    let mut is_finished =
        vec![false; usize::try_from(agent_count).unwrap_or(0)];
    let mut is_on_path = is_finished.clone();
    let mut has_cycle = false;
    for start in 0..is_finished.len() {
        visit(
            start,
            edges,
            &mut is_on_path,
            &mut is_finished,
            &mut has_cycle,
        );
    }
    has_cycle
}

fn visit(
    step: usize,
    edges: &DrawnEdges,
    is_on_path: &mut [bool],
    is_finished: &mut [bool],
    has_cycle: &mut bool,
) {
    if is_finished[step] {
        return;
    }
    if is_on_path[step] {
        *has_cycle = true;
        return;
    }
    is_on_path[step] = true;
    for (from, to) in edges {
        let from_index = usize::try_from(*from).unwrap_or(0);
        if from_index == step {
            let to_index = usize::try_from(*to).unwrap_or(0);
            visit(to_index, edges, is_on_path, is_finished, has_cycle);
        }
    }
    is_on_path[step] = false;
    is_finished[step] = true;
}

fn outcome_for(position: usize) -> String {
    format!("outcome {position}")
}

fn validate_drawn_graph(
    agent_count: u128,
    connections: Vec<AgentConnection>,
) -> Result<(), WorkflowProblem> {
    let workflow = routing_workflow(agent_count, connections);
    validate_workflow(&workflow)
}

proptest! {
    #[test]
    fn test_has_cycle_property_agrees_with_a_depth_first_search(
        (agent_count, edges) in graph(),
    ) {
        let mut connections = Vec::new();
        for (from, to) in &edges {
            connections.push(connect(*from, *to, None, None));
        }

        let verdict = validate_drawn_graph(agent_count, connections);

        let is_cycle = verdict == Err(WorkflowProblem::Cycle);
        let expected = has_cycle_by_depth_search(agent_count, &edges);
        prop_assert_eq!(is_cycle, expected);
        prop_assert_eq!(verdict.is_ok(), !is_cycle);
    }

    #[test]
    fn test_has_cycle_property_conditions_never_excuse_a_cycle(
        (agent_count, edges) in graph(),
    ) {
        let mut connections = Vec::new();
        for (position, (from, to)) in edges.iter().enumerate() {
            let outcome = outcome_for(position);
            connections.push(connect(*from, *to, Some(&outcome), None));
        }

        let is_cycle = validate_drawn_graph(agent_count, connections)
            == Err(WorkflowProblem::Cycle);

        let expected = has_cycle_by_depth_search(agent_count, &edges);
        prop_assert_eq!(is_cycle, expected);
    }

    #[test]
    fn test_has_cycle_property_a_round_limit_turns_a_back_edge_into_a_loop(
        chain_length in 2..=LARGEST_AGENT_COUNT,
        target in 0..LARGEST_AGENT_COUNT,
    ) {
        let source = chain_length - 1;
        let target = target % source;
        let mut connections = Vec::new();
        for number in 1..chain_length {
            connections.push(connect(number - 1, number, None, None));
        }
        let back_edge = connect(source, target, Some(BACK_OUTCOME), None);
        let back_loop = AgentConnection {
            round_limit: Some(LOOP_ROUNDS),
            ..back_edge.clone()
        };
        let mut with_edge = connections.clone();
        with_edge.push(back_edge);
        connections.push(back_loop);

        let edge_workflow = routing_workflow(chain_length, with_edge);
        let edge_verdict = validate_workflow(&edge_workflow);
        let loop_verdict =
            validate_workflow(&routing_workflow(chain_length, connections));

        prop_assert_eq!(edge_verdict, Err(WorkflowProblem::Cycle));
        prop_assert_eq!(loop_verdict, Ok(()));
    }
}
