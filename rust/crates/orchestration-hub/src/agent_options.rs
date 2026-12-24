use orchestration_core::agent_catalog::{
    AgentChoiceProblem, check_agent_choice,
};
use orchestration_core::agent_choice::{AgentChoice, AgentEffort};
use orchestration_core::workflow::AgentKind;

const MODEL_OPTION: &str = "--model";
const CLAUDE_EFFORT_OPTION: &str = "--effort";
const CODEX_SETTING_OPTION: &str = "-c";
const CODEX_EFFORT_SETTING: &str = "model_reasoning_effort";

pub(crate) fn describe_chosen_options(
    choice: &AgentChoice,
) -> Result<Vec<String>, AgentChoiceProblem> {
    check_agent_choice(choice)?;

    let mut options = Vec::new();
    if let Some(model) = &choice.model {
        options.extend([MODEL_OPTION.to_owned(), model.clone()]);
    }
    if let Some(effort) = choice.effort {
        options.extend(describe_effort(choice.agent, effort));
    }
    Ok(options)
}

fn describe_effort(agent: AgentKind, effort: AgentEffort) -> Vec<String> {
    let effort_name = effort.name_for_programs();
    match agent {
        AgentKind::ClaudeCode => {
            vec![CLAUDE_EFFORT_OPTION.to_owned(), effort_name.to_owned()]
        }
        AgentKind::Codex => vec![
            CODEX_SETTING_OPTION.to_owned(),
            format!("{CODEX_EFFORT_SETTING}={effort_name}"),
        ],
        AgentKind::GeminiCli => Vec::new(),
    }
}
