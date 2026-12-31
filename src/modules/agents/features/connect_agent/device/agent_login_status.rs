use serde::Serialize;

use crate::devices::{Node, NodeError};

use super::agent_credentials::AgentCredentialKind;
use super::agent_reporting::list_container_agents;
use super::login_checks::{
    check_known_logins, find_kept_credential, list_login_places,
};
use crate::agents::shared::{AgentLoginState, AgentPlace, RunnerAgent};

#[derive(Debug, Serialize)]
pub(super) struct AgentLoginStatusView {
    claude_login: AgentLoginState,
    codex_login: AgentLoginState,
    gemini_login: AgentLoginState,
    container_credential: Option<AgentCredentialKind>,
    container_logins: Vec<RunnerAgent>,
    extra_logins: Vec<RunnerAgent>,
    left_logins: Vec<RunnerAgent>,
}

pub(super) async fn read_agent_login_status(
    node: &Node,
) -> Result<AgentLoginStatusView, NodeError> {
    check_known_logins(node).await?;
    let checked = node.known_logins().read_latest();
    let kept_logins = checked.kept_logins.as_deref();
    Ok(AgentLoginStatusView {
        claude_login: checked.logins.claude_code,
        codex_login: checked.logins.codex,
        gemini_login: checked.logins.gemini_cli,
        container_credential: kept_logins.and_then(find_kept_credential),
        container_logins: list_container_agents(kept_logins, &[]),
        extra_logins: checked.extra_logins,
        left_logins: list_left_logins(node)?,
    })
}

fn list_left_logins(node: &Node) -> Result<Vec<RunnerAgent>, NodeError> {
    if list_login_places(node)?.contains(&AgentPlace::LocalProcess) {
        return Ok(Vec::new());
    }
    let folders = node.known_logins().subscription_folders();
    let mut left_subscriptions = folders.list()?;
    left_subscriptions.extend(folders.list_unfinished()?);
    let mut left_logins = Vec::new();
    for subscription in left_subscriptions {
        left_logins.push(RunnerAgent {
            agent: subscription.agent,
            subscription: Some(subscription.number),
            place: AgentPlace::LocalProcess,
            state: AgentLoginState::Unknown,
        });
    }
    Ok(left_logins)
}
