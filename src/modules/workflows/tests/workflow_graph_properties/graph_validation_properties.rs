use agon_modules::workflows::{
    StepKind, WorkflowAgent, WorkflowProblem, validate_workflow,
};
use proptest::collection::vec;
use proptest::prelude::*;

use crate::support::business_rules::routing_fixtures::{
    connect, routing_agent, routing_workflow,
};
use crate::support::business_rules::workflow_strategies::{
    agent_identifier, workflow_from_parts,
};

const LARGEST_AGENT_COUNT: u128 = 6;
const UNKNOWN_NUMBER: u128 = 999;
const BACK_OUTCOME: &str = "back again";

type Verdict = Result<(), WorkflowProblem>;

fn validate_with_an_extra_agent(
    agent_count: u128,
    extra_agent: WorkflowAgent,
) -> Verdict {
    let mut agents = routing_workflow(agent_count, Vec::new()).agents;
    agents.push(extra_agent);
    let workflow = workflow_from_parts(agents, Vec::new());
    validate_workflow(&workflow)
}

fn repeated_id_problem(repeated: u128) -> Verdict {
    Err(WorkflowProblem::DuplicateAgentId {
        agent_id: agent_identifier(repeated),
    })
}

fn agent_named(number: u128, name: &str) -> WorkflowAgent {
    WorkflowAgent {
        name: name.to_owned(),
        ..routing_agent(number, StepKind::Agent)
    }
}

proptest! {
    #[test]
    fn test_validate_unique_agents_property_a_repeated_id_is_named(
        agent_count in 1..=LARGEST_AGENT_COUNT,
        repeated in 0..LARGEST_AGENT_COUNT,
    ) {
        let repeated = repeated % agent_count;
        let copy = agent_named(repeated, "a copy with its own name");

        let verdict = validate_with_an_extra_agent(agent_count, copy);

        prop_assert_eq!(verdict, repeated_id_problem(repeated));
    }

    #[test]
    fn test_validate_unique_agents_property_the_first_repeated_name_is_named(
        names in vec("[a-c]{1,2}", 2..=6),
    ) {
        let mut agents = Vec::new();
        for (number, name) in (0_u128..).zip(&names) {
            agents.push(agent_named(number, name));
        }

        let workflow = workflow_from_parts(agents, Vec::new());
        let verdict = validate_workflow(&workflow);

        let mut seen: Vec<&String> = Vec::new();
        let first_repeat = names.iter().find(|name| {
            let is_repeat = seen.contains(name);
            seen.push(name);
            is_repeat
        });
        let expected = first_repeat.map_or(Ok(()), |name| {
            Err(WorkflowProblem::DuplicateAgentName { name: name.clone() })
        });
        prop_assert_eq!(verdict, expected);
    }

    #[test]
    fn test_validate_unique_agents_property_a_full_copy_is_a_repeated_id(
        agent_count in 1..=LARGEST_AGENT_COUNT,
        repeated in 0..LARGEST_AGENT_COUNT,
    ) {
        let repeated = repeated % agent_count;
        let full_copy = routing_agent(repeated, StepKind::Agent);

        let verdict = validate_with_an_extra_agent(agent_count, full_copy);

        prop_assert_eq!(verdict, repeated_id_problem(repeated));
    }

    #[test]
    fn test_validate_connection_property_names_the_first_unknown_end(
        agent_count in 1..=LARGEST_AGENT_COUNT,
        known in 0..LARGEST_AGENT_COUNT,
        is_from_unknown in any::<bool>(),
        is_to_unknown in any::<bool>(),
    ) {
        prop_assume!(is_from_unknown || is_to_unknown);
        let known = known % agent_count;
        let from = if is_from_unknown { UNKNOWN_NUMBER } else { known };
        let to = if is_to_unknown { UNKNOWN_NUMBER + 1 } else { known };
        let workflow =
            routing_workflow(agent_count, vec![connect(from, to, None, None)]);

        let verdict = validate_workflow(&workflow);

        let unknown = if is_from_unknown { from } else { to };
        prop_assert_eq!(
            verdict,
            Err(WorkflowProblem::UnknownConnectionEnd {
                agent_id: agent_identifier(unknown),
            })
        );
    }

    #[test]
    fn test_validate_connection_property_a_self_loop_is_a_self_connection(
        agent_count in 1..=LARGEST_AGENT_COUNT,
        looped in 0..LARGEST_AGENT_COUNT,
        round_limit in proptest::option::of(1..=10_u32),
    ) {
        let looped = looped % agent_count;
        let condition = round_limit.map(|_| BACK_OUTCOME);
        let connection = connect(looped, looped, condition, round_limit);
        let workflow = routing_workflow(agent_count, vec![connection]);

        let verdict = validate_workflow(&workflow);

        prop_assert_eq!(
            verdict,
            Err(WorkflowProblem::SelfConnection {
                agent_id: agent_identifier(looped),
            })
        );
    }

    #[test]
    fn test_validate_connection_property_unknown_ends_come_before_self(
        agent_count in 1..=LARGEST_AGENT_COUNT,
    ) {
        let unknown = connect(UNKNOWN_NUMBER, UNKNOWN_NUMBER, None, None);
        let workflow = routing_workflow(agent_count, vec![unknown]);

        let verdict = validate_workflow(&workflow);

        prop_assert_eq!(
            verdict,
            Err(WorkflowProblem::UnknownConnectionEnd {
                agent_id: agent_identifier(UNKNOWN_NUMBER),
            })
        );
    }
}
