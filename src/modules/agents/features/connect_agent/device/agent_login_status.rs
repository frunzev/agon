use serde::Serialize;

use crate::devices::{Node, NodeError};

use super::agent_credentials::AgentCredentialKind;
use crate::agents::shared::{AgentLoginState, RunnerAgent};

#[derive(Debug, Serialize)]
pub(super) struct AgentLoginStatusView {
    claude_login: AgentLoginState,
    codex_login: AgentLoginState,
    gemini_login: AgentLoginState,
    container_credential: Option<AgentCredentialKind>,
    extra_logins: Vec<RunnerAgent>,
}

pub(super) async fn read_agent_login_status(
    node: &Node,
) -> Result<AgentLoginStatusView, NodeError> {
    let local_logins = node.known_logins().check_again().await?;
    let kept_credential = node.agent_credentials().current();
    Ok(AgentLoginStatusView {
        claude_login: local_logins.claude_code,
        codex_login: local_logins.codex,
        gemini_login: local_logins.gemini_cli,
        container_credential: kept_credential.map(|kept| kept.kind()),
        extra_logins: node.known_logins().list_extra_logins(),
    })
}
