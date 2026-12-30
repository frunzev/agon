use crate::agents::features::connect_agent::{
    API_KEY_VARIABLE, LONG_LIVED_TOKEN_VARIABLE,
};
use crate::agents::shared::AgentKind;

const CLAUDE_KEY_VARIABLES: &[&str] =
    &[LONG_LIVED_TOKEN_VARIABLE, API_KEY_VARIABLE];
const CODEX_KEY_VARIABLES: &[&str] = &["CODEX_API_KEY"];
const GEMINI_KEY_VARIABLES: &[&str] = &["GEMINI_API_KEY"];

#[must_use]
pub const fn list_key_variables(agent: AgentKind) -> &'static [&'static str] {
    match agent {
        AgentKind::ClaudeCode => CLAUDE_KEY_VARIABLES,
        AgentKind::Codex => CODEX_KEY_VARIABLES,
        AgentKind::GeminiCli => GEMINI_KEY_VARIABLES,
    }
}
