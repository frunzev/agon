use orchestration_core::agent_kind_label::describe_agent_kind;
use orchestration_core::agent_place::AgentPlace;
use orchestration_core::workflow::AgentKind;
use orchestration_hub::agent_command::{
    CLAUDE_PROGRAM, CODEX_PROGRAM, GEMINI_PROGRAM,
};

use crate::node_error::NodeError;

pub(super) type LoginWords = &'static [&'static str];

const CLAUDE_LOCAL_LOGIN: LoginWords = &[CLAUDE_PROGRAM, "auth", "login"];
const CLAUDE_CONTAINER_LOGIN: LoginWords = &[CLAUDE_PROGRAM, "setup-token"];
const CODEX_LOCAL_LOGIN: LoginWords = &[CODEX_PROGRAM, "login"];
const GEMINI_LOCAL_LOGIN: LoginWords = &[GEMINI_PROGRAM];

pub(super) fn choose_login_words(
    agent: AgentKind,
    place: AgentPlace,
) -> Result<LoginWords, NodeError> {
    match (agent, place) {
        (AgentKind::ClaudeCode, AgentPlace::LocalProcess) => {
            Ok(CLAUDE_LOCAL_LOGIN)
        }
        (AgentKind::ClaudeCode, AgentPlace::Container) => {
            Ok(CLAUDE_CONTAINER_LOGIN)
        }
        (AgentKind::Codex, AgentPlace::LocalProcess) => Ok(CODEX_LOCAL_LOGIN),
        (AgentKind::GeminiCli, AgentPlace::LocalProcess) => {
            Ok(GEMINI_LOCAL_LOGIN)
        }
        (AgentKind::Codex | AgentKind::GeminiCli, AgentPlace::Container) => {
            Err(NodeError::NoContainerLogin(describe_agent_kind(agent)))
        }
    }
}
