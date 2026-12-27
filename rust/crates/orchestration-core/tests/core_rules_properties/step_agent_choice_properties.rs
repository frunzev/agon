use orchestration_core::agent_catalog::check_agent_choice;
use orchestration_core::agent_choice::{
    AgentChoice, AgentEffort, read_step_choice,
};
use orchestration_core::workflow::{StepKind, Workflow, WorkflowAgent};
use orchestration_core::workflow_document::render_workflow_document;
use orchestration_core::workflow_graph::{WorkflowProblem, validate_workflow};
use orchestration_core::yaml_text::render_yaml_scalar;
use proptest::option;
use proptest::prelude::*;
use proptest::sample::select;

use crate::core_rules_properties::agent_choice_strategies::{
    EVERY_EFFORT, any_subscription_number, offered_choice,
};
use crate::entity_strategies::agent_kind;
use crate::routing_fixtures::routing_agent;
use crate::workflow_strategies::workflow_from_parts;

const STEP_NUMBER: u128 = 1;
const MODEL_LINE_START: &str = "    model: ";
const EFFORT_LINE_START: &str = "    effort: ";
const SUBSCRIPTION_LINE_START: &str = "    subscription: ";

fn step_with(choice: AgentChoice) -> WorkflowAgent {
    WorkflowAgent {
        kind: Some(choice.agent),
        subscription: choice.subscription,
        model: choice.model,
        effort: choice.effort,
        ..routing_agent(STEP_NUMBER, StepKind::Agent)
    }
}

fn workflow_of(step: WorkflowAgent) -> Workflow {
    workflow_from_parts(vec![step], Vec::new())
}

fn read_line(document: &str, line_start: &str) -> Option<String> {
    let mut lines = document.lines();
    lines
        .find_map(|line| line.strip_prefix(line_start))
        .map(str::to_owned)
}

fn any_choice() -> impl Strategy<Value = AgentChoice> {
    (
        agent_kind(),
        option::of(any_subscription_number()),
        option::of("[a-z0-9.-]{1,12}"),
        option::of(select(&EVERY_EFFORT[..])),
    )
        .prop_map(|(agent, subscription, model, effort)| AgentChoice {
            agent,
            subscription,
            model,
            effort,
        })
}

proptest! {
    #[test]
    fn test_read_step_choice_property_reads_back_the_choice_of_a_step(
        choice in any_choice(),
    ) {
        let step = step_with(choice.clone());

        prop_assert_eq!(read_step_choice(&step), Some(choice));
    }

    #[test]
    fn test_validate_workflow_property_follows_the_catalog_for_each_step(
        choice in prop_oneof![any_choice(), offered_choice()],
    ) {
        let workflow = workflow_of(step_with(choice.clone()));

        let verdict = validate_workflow(&workflow);

        let expected = check_agent_choice(&choice).map_err(|problem| {
            WorkflowProblem::InvalidAgentChoice {
                step_name: workflow.agents[0].name.clone(),
                problem,
            }
        });
        prop_assert_eq!(verdict, expected);
    }

    #[test]
    fn test_validate_workflow_property_refuses_options_without_an_agent(
        choice in any_choice(),
        is_person in any::<bool>(),
    ) {
        prop_assume!(choice != AgentChoice::plain(choice.agent));
        let step = step_with(choice);
        let step = if is_person {
            WorkflowAgent { step_kind: StepKind::Person, ..step }
        } else {
            WorkflowAgent { kind: None, ..step }
        };
        let step_name = step.name.clone();

        let verdict = validate_workflow(&workflow_of(step));

        let problem = WorkflowProblem::ChoiceWithoutAgent { step_name };
        prop_assert_eq!(verdict, Err(problem));
    }

    #[test]
    fn test_render_workflow_document_property_names_only_a_made_choice(
        choice in any_choice(),
    ) {
        let document =
            render_workflow_document(&workflow_of(step_with(choice.clone())));

        let effort_name = choice.effort.map(AgentEffort::name_for_programs);
        let effort_line = read_line(&document, EFFORT_LINE_START);
        prop_assert_eq!(effort_line.as_deref(), effort_name);
        let quoted_model = choice.model.as_deref().map(render_yaml_scalar);
        let model_line = read_line(&document, MODEL_LINE_START);
        prop_assert_eq!(model_line, quoted_model);
        let number = choice.subscription.map(u32::from);
        let number_line = read_line(&document, SUBSCRIPTION_LINE_START);
        prop_assert_eq!(number_line, number.map(|number| number.to_string()));
    }

    #[test]
    fn test_render_workflow_document_property_options_only_add_lines(
        choice in any_choice(),
    ) {
        let plain = AgentChoice::plain(choice.agent);
        let plain_document =
            render_workflow_document(&workflow_of(step_with(plain)));
        let document =
            render_workflow_document(&workflow_of(step_with(choice)));

        let mut remaining_lines = Vec::new();
        for line in document.lines() {
            let is_option = line.starts_with(MODEL_LINE_START)
                || line.starts_with(EFFORT_LINE_START)
                || line.starts_with(SUBSCRIPTION_LINE_START);
            if !is_option {
                remaining_lines.push(line);
            }
        }
        let plain_lines: Vec<&str> = plain_document.lines().collect();
        prop_assert_eq!(remaining_lines, plain_lines);
    }
}
