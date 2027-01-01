use std::path::Path;

use agon_shared::processes::CommandSpecification;
use tokio::runtime::Handle;

use super::login_outcome::LoginOutcome;
use super::login_words::LoginWords;
use crate::agents::features::connect_agent::AgentCredentialKind;
use crate::agents::shared::{
    AgentSandbox, LoginForm, LoginOwner, MachineRemovals, SandboxEngine,
    SandboxMachine, keep_account, keep_secret, name_run_sandbox,
};
use crate::devices::NodeError;

#[derive(Debug)]
pub struct LoginSandbox {
    engine: SandboxEngine,
    machine: Option<SandboxMachine>,
    runtime: Handle,
}

impl LoginSandbox {
    pub async fn open(
        sandbox: AgentSandbox,
        folder: &Path,
        removals: &MachineRemovals,
    ) -> Result<Self, NodeError> {
        let engine = sandbox.engine;
        let name = name_run_sandbox(folder);
        let hosts = &sandbox.allowed_hosts;
        let machine = SandboxMachine::create(&engine, name, hosts, removals)
            .await
            .map_err(|problem| {
                NodeError::SandboxUnreachable(problem.to_string())
            })?;
        Ok(Self {
            engine,
            machine: Some(machine),
            runtime: Handle::current(),
        })
    }

    pub(super) fn describe_login(
        &self,
        words: LoginWords,
    ) -> CommandSpecification {
        self.engine.describe_terminal(self.name_machine(), words)
    }

    pub(super) fn keep(
        &self,
        owner: LoginOwner,
        outcome: LoginOutcome,
    ) -> Result<(), String> {
        let engine = &self.engine;
        let keeping = async {
            match outcome {
                LoginOutcome::LoggedIn => {
                    keep_account(engine, owner, self.name_machine())
                        .await
                        .map_err(|problem| problem.to_string())
                }
                LoginOutcome::Connected(credential) => {
                    let form = choose_form(credential.kind());
                    let secret = credential.secret();
                    keep_secret(engine, owner, form, secret)
                        .await
                        .map_err(|problem| problem.to_string())
                }
                LoginOutcome::Failed(problem) => Err(problem),
            }
        };
        self.runtime.block_on(keeping)
    }

    fn name_machine(&self) -> &str {
        self.machine.as_ref().map_or("", SandboxMachine::name)
    }
}

impl Drop for LoginSandbox {
    fn drop(&mut self) {
        let _entered_runtime = self.runtime.enter();
        drop(self.machine.take());
    }
}

#[must_use]
pub const fn choose_form(kind: AgentCredentialKind) -> LoginForm {
    match kind {
        AgentCredentialKind::LongLivedToken => LoginForm::Token,
        AgentCredentialKind::ApiKey => LoginForm::ApiKey,
    }
}
