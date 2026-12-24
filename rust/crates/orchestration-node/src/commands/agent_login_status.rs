use orchestration_core::runner_agents::AgentLoginState;
use serde::Serialize;

use crate::agent_credentials::AgentCredentialKind;
use crate::node::Node;

#[derive(Debug, Serialize)]
pub(super) struct AgentLoginStatusView {
    claude_login: AgentLoginState,
    codex_login: AgentLoginState,
    gemini_login: AgentLoginState,
    container_credential: Option<AgentCredentialKind>,
}

pub(super) async fn read_agent_login_status(
    node: &Node,
) -> AgentLoginStatusView {
    let local_logins = node.known_logins().check_again().await;
    let kept_credential = node.agent_credentials().current();
    AgentLoginStatusView {
        claude_login: local_logins.claude_code,
        codex_login: local_logins.codex,
        gemini_login: local_logins.gemini_cli,
        container_credential: kept_credential.map(|kept| kept.kind()),
    }
}
