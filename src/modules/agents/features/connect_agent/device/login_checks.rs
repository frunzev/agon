use std::collections::BTreeMap;
use std::io::Error;

use super::agent_credentials::AgentCredentialKind;
use super::agent_login::choose_form;
use super::login_logging::log_unread_logins;
use crate::agents::shared::{
    AgentKind, AgentPlace, AgentSandbox, KeptLogin, LoginOwner, SandboxEngine,
    detect_sandbox, keep_secret, list_kept_logins,
};
use crate::agents::{describe_sandbox, list_offered_places, offer_sandboxes};
use crate::devices::{Node, NodeError};

pub async fn refresh_known_logins(node: &Node) -> Result<(), NodeError> {
    let known_logins = node.known_logins();
    let Some(_only_check) = known_logins.begin_refresh() else {
        return Ok(());
    };
    if known_logins.needs_check() {
        check_known_logins(node).await?;
    }
    Ok(())
}

pub(super) async fn check_known_logins(node: &Node) -> Result<(), NodeError> {
    let offered_places = list_login_places(node)?;
    let asks_this_computer =
        offered_places.contains(&AgentPlace::LocalProcess);
    let kept_logins = if offered_places.contains(&AgentPlace::Container) {
        read_kept_logins(node).await
    } else {
        None
    };
    node.known_logins()
        .check_again(asks_this_computer, kept_logins)
        .await
}

pub(super) fn list_login_places(
    node: &Node,
) -> Result<Vec<AgentPlace>, NodeError> {
    let runner_state = node.runner_state();
    let settings = runner_state
        .settings_in_effect()
        .ok_or(NodeError::RunnerUnavailable)?;
    Ok(list_offered_places(runner_state, &settings))
}

pub(super) fn describe_login_sandbox(
    node: &Node,
) -> Result<AgentSandbox, NodeError> {
    let settings = node
        .runner_state()
        .settings_in_effect()
        .ok_or(NodeError::RunnerUnavailable)?;
    let detected = detect_sandbox();
    let offered =
        offer_sandboxes(&settings, &[AgentPlace::Container], &detected);
    let settings = offered.first().unwrap_or(&detected);
    Ok(describe_sandbox(
        settings,
        node.data_directory(),
        BTreeMap::new(),
    ))
}

async fn read_kept_logins(node: &Node) -> Option<Vec<KeptLogin>> {
    let sandbox = describe_login_sandbox(node).ok()?;
    let reading = async {
        move_credential_into_sandbox(node, &sandbox.engine).await?;
        list_kept_logins(&sandbox.engine).await
    };
    match reading.await {
        Ok(kept_logins) => Some(kept_logins),
        Err(problem) => {
            let problem = NodeError::SandboxUnreachable(problem.to_string());
            log_unread_logins(&problem);
            None
        }
    }
}

async fn move_credential_into_sandbox(
    node: &Node,
    engine: &SandboxEngine,
) -> Result<(), Error> {
    let Some(credential) = node.agent_credentials().current() else {
        return Ok(());
    };
    let owner = LoginOwner {
        agent: AgentKind::ClaudeCode,
        subscription: None,
    };
    let kept_logins = list_kept_logins(engine).await?;
    let is_replaced = kept_logins.iter().any(|kept| kept.owner == owner);
    if !is_replaced {
        let form = choose_form(credential.kind());
        let secret = credential.secret();
        keep_secret(engine, owner, form, secret).await?;
    }
    node.agent_credentials().forget().map_err(Error::other)
}

pub(super) fn find_kept_credential(
    kept_logins: &[KeptLogin],
) -> Option<AgentCredentialKind> {
    let owner = LoginOwner {
        agent: AgentKind::ClaudeCode,
        subscription: None,
    };
    let kept = kept_logins.iter().find(|kept| kept.owner == owner)?;
    [
        AgentCredentialKind::LongLivedToken,
        AgentCredentialKind::ApiKey,
    ]
    .into_iter()
    .find(|kind| choose_form(*kind) == kept.form)
}
