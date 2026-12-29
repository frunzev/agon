use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use orchestration_core::agent_kind_label::label_agent_kind;
use orchestration_core::agent_subscription::ExtraSubscription;
use orchestration_core::workflow::AgentKind;

pub const SUBSCRIPTIONS_FOLDER_NAME: &str = "agent-subscriptions";
pub(crate) const CLAUDE_FOLDER_VARIABLE: &str = "CLAUDE_CONFIG_DIR";
pub(crate) const CODEX_FOLDER_VARIABLE: &str = "CODEX_HOME";
pub const GEMINI_FOLDER_VARIABLE: &str = "GEMINI_CLI_HOME";
const REMOVED_ENDING: &str = ".removed";
const CLAUDE_SECRET_VARIABLES: &[&str] = &[
    "ANTHROPIC_API_KEY",
    "ANTHROPIC_AUTH_TOKEN",
    "CLAUDE_CODE_OAUTH_TOKEN",
];
const CODEX_SECRET_VARIABLES: &[&str] =
    &["CODEX_API_KEY", "CODEX_ACCESS_TOKEN", "OPENAI_API_KEY"];
const GEMINI_SECRET_VARIABLES: &[&str] = &["GEMINI_API_KEY", "GOOGLE_API_KEY"];

#[must_use]
pub fn locate_subscription_folder(
    data_directory: &Path,
    subscription: ExtraSubscription,
) -> PathBuf {
    data_directory
        .join(SUBSCRIPTIONS_FOLDER_NAME)
        .join(subscription.label())
}

#[must_use]
pub fn locate_removal_mark(
    data_directory: &Path,
    agent: AgentKind,
) -> PathBuf {
    let label = label_agent_kind(agent);
    data_directory
        .join(SUBSCRIPTIONS_FOLDER_NAME)
        .join(format!("{label}{REMOVED_ENDING}"))
}

#[must_use]
pub fn is_agent_removed(data_directory: &Path, agent: AgentKind) -> bool {
    locate_removal_mark(data_directory, agent)
        .try_exists()
        .unwrap_or(true)
}

#[must_use]
pub fn build_subscription_environment(
    agent: AgentKind,
    subscription_folder: &Path,
) -> BTreeMap<String, String> {
    let mut environment = BTreeMap::new();
    for variable in list_secret_variables(agent) {
        environment.insert((*variable).to_owned(), String::new());
    }
    environment.insert(
        name_folder_variable(agent).to_owned(),
        subscription_folder.display().to_string(),
    );
    environment
}

const fn name_folder_variable(agent: AgentKind) -> &'static str {
    match agent {
        AgentKind::ClaudeCode => CLAUDE_FOLDER_VARIABLE,
        AgentKind::Codex => CODEX_FOLDER_VARIABLE,
        AgentKind::GeminiCli => GEMINI_FOLDER_VARIABLE,
    }
}

const fn list_secret_variables(agent: AgentKind) -> &'static [&'static str] {
    match agent {
        AgentKind::ClaudeCode => CLAUDE_SECRET_VARIABLES,
        AgentKind::Codex => CODEX_SECRET_VARIABLES,
        AgentKind::GeminiCli => GEMINI_SECRET_VARIABLES,
    }
}
