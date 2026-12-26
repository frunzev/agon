use orchestration_core::step_limits::{StepLimits, describe_time_limit};
use orchestration_core::workflow::{StepKind, Workflow, WorkflowAgent};
use orchestration_core::workflow_document::render_workflow_document;
use orchestration_core::workflow_graph::{WorkflowProblem, validate_workflow};
use proptest::collection::vec;
use proptest::option;
use proptest::prelude::*;

use crate::workflow_graph_properties::document_reading::{
    document_workflow, read_block_of, replace_agent,
};
use crate::workflow_strategies::acyclic_workflow_with_agent_counts;

const HOST_PATTERN: &str = "[a-z0-9]{1,8}(-[a-z0-9]{1,4})?\\.[a-z]{2,5}";
const BAD_HOST_PATTERN: &str = "[a-z]{0,5}[ ,/:*\"A-Z_\n][a-z]{0,5}|-[a-z]+|";

fn step_limits() -> impl Strategy<Value = StepLimits> {
    (option::of(1..=u32::MAX), vec(HOST_PATTERN, 0..4)).prop_map(
        |(time_limit_seconds, allowed_hosts)| StepLimits {
            time_limit_seconds,
            allowed_hosts,
        },
    )
}

fn limit_step(
    workflow: &Workflow,
    position: usize,
    step_kind: StepKind,
    limits: StepLimits,
) -> Workflow {
    let step = WorkflowAgent {
        step_kind,
        limits,
        ..workflow.agents[position].clone()
    };
    replace_agent(workflow, position, step)
}

fn read_seconds(description: &str) -> Option<u32> {
    let unit = description.chars().last()?;
    let count: u32 = description.strip_suffix(unit)?.parse().ok()?;
    let seconds_in_unit = match unit {
        'h' => 3600,
        'm' => 60,
        's' => 1,
        _ => return None,
    };
    count.checked_mul(seconds_in_unit)
}

proptest! {
    #[test]
    fn test_describe_time_limit_property_reads_back_as_the_same_time(
        count in 1..=100_000_u32,
        seconds_in_unit in prop::sample::select(vec![1, 60, 3600]),
    ) {
        let seconds = count * seconds_in_unit;

        let description = describe_time_limit(seconds);

        prop_assert_eq!(read_seconds(&description), Some(seconds));
    }

    #[test]
    fn test_step_limits_property_survive_a_json_round_trip(
        limits in step_limits(),
    ) {
        let text = serde_json::to_string(&limits)?;
        let read: StepLimits = serde_json::from_str(&text)?;

        prop_assert_eq!(read, limits);
    }

    #[test]
    fn test_render_limits_property_the_signed_text_names_each_limit(
        workflow in document_workflow(),
        limits in step_limits(),
        pick in any::<prop::sample::Index>(),
    ) {
        let position = pick.index(workflow.agents.len());
        let limited =
            limit_step(&workflow, position, StepKind::Agent, limits.clone());

        let document = render_workflow_document(&limited);
        let block = read_block_of(&document, &limited.agents[position].name);

        let time_line = block.iter().find(|line| line.contains("timeout: "));
        let site_line = block.iter().find(|line| line.contains("egress: "));
        prop_assert_eq!(
            time_line.is_some(),
            limits.time_limit_seconds.is_some()
        );
        prop_assert_eq!(site_line.is_some(), !limits.allowed_hosts.is_empty());
        for host in &limits.allowed_hosts {
            prop_assert!(site_line.is_some_and(|line| line.contains(host)));
        }
    }

    #[test]
    fn test_validate_step_limits_property_only_agents_take_real_limits(
        workflow in acyclic_workflow_with_agent_counts(1..=4),
        limits in step_limits(),
        bad_host in BAD_HOST_PATTERN,
        pick in any::<prop::sample::Index>(),
    ) {
        let position = pick.index(workflow.agents.len());
        let step_name = workflow.agents[position].name.clone();
        let agent = StepKind::Agent;
        let limited = limit_step(&workflow, position, agent, limits.clone());
        prop_assert_eq!(validate_workflow(&limited), Ok(()));

        let no_time = StepLimits {
            time_limit_seconds: Some(0),
            ..limits.clone()
        };
        let timeless = limit_step(&workflow, position, agent, no_time);
        prop_assert_eq!(
            validate_workflow(&timeless),
            Err(WorkflowProblem::EmptyTimeLimit {
                step_name: step_name.clone(),
            })
        );

        let bad_site = StepLimits {
            allowed_hosts: vec![bad_host.clone()],
            ..limits
        };
        let open = limit_step(&workflow, position, agent, bad_site.clone());
        prop_assert_eq!(
            validate_workflow(&open),
            Err(WorkflowProblem::InvalidHost {
                step_name: step_name.clone(),
                host: bad_host,
            })
        );

        let person = StepKind::Person;
        let asked = limit_step(&workflow, position, person, bad_site);
        prop_assert_eq!(
            validate_workflow(&asked),
            Err(WorkflowProblem::LimitsWithoutAgent { step_name })
        );
    }
}
