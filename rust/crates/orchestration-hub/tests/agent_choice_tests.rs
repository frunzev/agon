use orchestration_core::agent_catalog::{
    AGENT_CATALOG, AgentChoiceProblem, check_agent_choice,
};
use orchestration_core::agent_choice::{AgentChoice, AgentEffort};
use orchestration_core::device::SandboxKind;
use orchestration_core::workflow::AgentKind;
use orchestration_hub::agent_command::{
    AgentCommandError, build_agent_command, build_claude_control_command,
};
use proptest::option;
use proptest::prelude::*;
use proptest::sample::select;

const PROMPT: &str = "fix the tests";
const EVERY_EFFORT: [AgentEffort; 5] = [
    AgentEffort::Low,
    AgentEffort::Medium,
    AgentEffort::High,
    AgentEffort::ExtraHigh,
    AgentEffort::Max,
];

fn any_choice() -> impl Strategy<Value = AgentChoice> {
    let mut agents = Vec::new();
    let mut models = Vec::new();
    for offer in AGENT_CATALOG {
        agents.push(offer.agent);
        for model in offer.models {
            models.push(model.identifier.to_owned());
        }
    }
    let model = prop_oneof![select(models), "-{0,2}[a-z ]{0,8}"];
    (
        select(agents),
        option::of(model),
        option::of(select(&EVERY_EFFORT[..])),
    )
        .prop_map(|(agent, model, effort)| AgentChoice {
            agent,
            subscription: None,
            model,
            effort,
        })
}

fn any_session() -> impl Strategy<Value = Option<String>> {
    option::of("[a-f0-9]{1,8}(-[a-f0-9]{1,12}){0,4}")
}

fn expected_options(choice: &AgentChoice) -> Vec<String> {
    let mut options = Vec::new();
    if let Some(model) = &choice.model {
        options.push("--model".to_owned());
        options.push(model.clone());
    }
    let Some(effort) = choice.effort else {
        return options;
    };
    let effort_name = effort.name_for_programs();
    if choice.agent == AgentKind::Codex {
        options.push("-c".to_owned());
        options.push(format!("model_reasoning_effort={effort_name}"));
    } else {
        options.push("--effort".to_owned());
        options.push(effort_name.to_owned());
    }
    options
}

fn without_choice_options(
    arguments: &[String],
    options: &[String],
) -> Option<Vec<String>> {
    if options.is_empty() {
        return Some(arguments.to_vec());
    }
    let mut windows = arguments.windows(options.len());
    let start = windows.position(|window| window == options)?;
    let mut remaining = arguments[..start].to_vec();
    remaining.extend_from_slice(&arguments[start + options.len()..]);
    Some(remaining)
}

proptest! {
    #[test]
    fn test_build_agent_command_property_adds_just_the_chosen_options(
        choice in any_choice(),
        session in any_session(),
    ) {
        let session = session.as_deref();
        let sandbox = SandboxKind::LocalProcess;
        let plain = AgentChoice::plain(choice.agent);
        let plain_command =
            build_agent_command(&plain, PROMPT, session, sandbox)
                .map_err(|error| TestCaseError::fail(error.to_string()))?;

        let command = build_agent_command(&choice, PROMPT, session, sandbox);

        if let Err(problem) = check_agent_choice(&choice) {
            let refusal = AgentCommandError::InvalidChoice(problem);
            prop_assert_eq!(command, Err(refusal));
            return Ok(());
        }
        let command = command
            .map_err(|error| TestCaseError::fail(error.to_string()))?;
        let options = expected_options(&choice);
        let remaining = without_choice_options(&command.arguments, &options);
        prop_assert_eq!(remaining, Some(plain_command.arguments));
    }

    #[test]
    fn test_build_agent_command_property_gemini_refuses_every_effort(
        effort in select(&EVERY_EFFORT[..]),
        session in any_session(),
    ) {
        let choice = AgentChoice {
            effort: Some(effort),
            ..AgentChoice::plain(AgentKind::GeminiCli)
        };

        let command = build_agent_command(
            &choice,
            PROMPT,
            session.as_deref(),
            SandboxKind::LocalProcess,
        );

        let is_refused = matches!(
            command,
            Err(AgentCommandError::InvalidChoice(
                AgentChoiceProblem::UnknownEffort { .. }
            ))
        );
        prop_assert!(is_refused, "{:?}", command);
    }

    #[test]
    fn test_build_claude_control_command_property_ends_with_the_choice(
        choice in any_choice(),
        session in any_session(),
    ) {
        prop_assume!(choice.agent == AgentKind::ClaudeCode);

        let control =
            build_claude_control_command(&choice, PROMPT, session.as_deref());

        if let Err(problem) = check_agent_choice(&choice) {
            let refusal = AgentCommandError::InvalidChoice(problem);
            prop_assert_eq!(control, Err(refusal));
            return Ok(());
        }
        let control = control
            .map_err(|error| TestCaseError::fail(error.to_string()))?;
        let options = expected_options(&choice);
        prop_assert!(control.command.arguments.ends_with(&options));
    }
}
