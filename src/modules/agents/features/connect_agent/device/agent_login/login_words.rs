use crate::agents::shared::{
    AgentKind, AgentPlace, CLAUDE_PROGRAM, CODEX_PROGRAM, GEMINI_PROGRAM,
    describe_agent_kind,
};
use crate::devices::NodeError;

pub type LoginWords = &'static [&'static str];

const CLAUDE_LOCAL_LOGIN: LoginWords = &[CLAUDE_PROGRAM, "auth", "login"];
const CLAUDE_CONTAINER_LOGIN: LoginWords = &[CLAUDE_PROGRAM, "setup-token"];
const CODEX_LOCAL_LOGIN: LoginWords = &[CODEX_PROGRAM, "login"];
const CODEX_CONTAINER_LOGIN: LoginWords =
    &[CODEX_PROGRAM, "login", "--device-auth"];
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
        (AgentKind::Codex, AgentPlace::Container) => Ok(CODEX_CONTAINER_LOGIN),
        (AgentKind::GeminiCli, AgentPlace::Container) => {
            Err(NodeError::NoContainerLogin(describe_agent_kind(agent)))
        }
    }
}
