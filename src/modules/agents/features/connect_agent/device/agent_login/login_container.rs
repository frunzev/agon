use std::path::Path;

use agon_shared::processes::CommandSpecification;
use tokio::runtime::Handle;

use super::login_outcome::LoginOutcome;
use super::login_words::LoginWords;
use crate::agents::features::connect_agent::AgentCredentialKind;
use crate::agents::shared::{
    AgentSandbox, ContainerGate, ContainerNetwork, LoginForm, LoginOwner,
    NetworkRemovals, describe_container_login, keep_account, keep_secret,
    limit_container_network,
};
use crate::devices::NodeError;

#[derive(Debug)]
pub struct LoginContainer {
    sandbox: AgentSandbox,
    runner_data: Box<Path>,
    gate: Option<ContainerGate>,
    runtime: Handle,
}

impl LoginContainer {
    pub async fn open(
        sandbox: AgentSandbox,
        runner_data: &Path,
        removals: &NetworkRemovals,
    ) -> Result<Self, NodeError> {
        let opened = limit_container_network(sandbox, runner_data, removals);
        let (sandbox, gate) = opened.await.map_err(|problem| {
            NodeError::SandboxUnreachable(problem.to_string())
        })?;
        Ok(Self {
            sandbox,
            runner_data: runner_data.into(),
            gate,
            runtime: Handle::current(),
        })
    }

    pub(super) fn describe_login(
        &self,
        words: LoginWords,
    ) -> CommandSpecification {
        let AgentSandbox {
            container, network, ..
        } = &self.sandbox;
        describe_container_login(container, network, words)
    }

    pub(super) fn keep(
        &self,
        owner: LoginOwner,
        outcome: LoginOutcome,
    ) -> Result<(), String> {
        let Self {
            sandbox,
            runner_data,
            ..
        } = self;
        let keeping = async {
            match outcome {
                LoginOutcome::LoggedIn => {
                    let home_volume = name_home_volume(sandbox);
                    keep_account(sandbox, runner_data, owner, home_volume)
                        .await
                        .map_err(|problem| problem.to_string())
                }
                LoginOutcome::Connected(credential) => {
                    let form = choose_form(credential.kind());
                    let secret = credential.secret();
                    keep_secret(sandbox, runner_data, owner, form, secret)
                        .await
                        .map_err(|problem| problem.to_string())
                }
                LoginOutcome::Failed(problem) => Err(problem),
            }
        };
        self.runtime.block_on(keeping)
    }
}

impl Drop for LoginContainer {
    fn drop(&mut self) {
        let _entered_runtime = self.runtime.enter();
        drop(self.gate.take());
    }
}

#[must_use]
pub const fn choose_form(kind: AgentCredentialKind) -> LoginForm {
    match kind {
        AgentCredentialKind::LongLivedToken => LoginForm::Token,
        AgentCredentialKind::ApiKey => LoginForm::ApiKey,
    }
}

fn name_home_volume(sandbox: &AgentSandbox) -> &str {
    match &sandbox.network {
        ContainerNetwork::Gated { name, .. } => name,
        ContainerNetwork::Closed => "",
    }
}
