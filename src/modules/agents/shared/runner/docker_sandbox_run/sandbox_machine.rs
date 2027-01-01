use std::io::Error;
use std::path::Path;

use super::engine_calls::call_engine;
use super::engine_start::{ensure_nothing_is_lent, start_engine};
use super::kept_logins::{keep_renewed_account, read_login};
use super::machine_claim::MachineClaim;
use super::machine_creation::create_machine;
use super::machine_notes::{ACCOUNT_NOTE, ENVIRONMENT_NOTE, write_note};
use super::machine_removals::MachineRemovals;
use crate::agents::shared::{
    API_KEY_VARIABLE, AgentSandbox, LONG_LIVED_TOKEN_VARIABLE, LoginForm,
    SandboxEngine, SandboxKind, describe_exports, list_sites,
    name_run_sandbox, opens_only,
};
use crate::tasks::{log_login_not_renewed, log_machine_removal_failure};

const SITES_NOT_LIMITED: &str =
    "the reachable sites cannot be limited, so no agent starts";

#[derive(Debug)]
pub struct SandboxMachine {
    engine: SandboxEngine,
    name: String,
    claim: Option<MachineClaim>,
    removals: MachineRemovals,
}

impl SandboxMachine {
    pub async fn create(
        engine: &SandboxEngine,
        name: String,
        hosts: &[String],
        removals: &MachineRemovals,
    ) -> Result<Self, Error> {
        start_engine(engine).await?;
        ensure_nothing_is_lent(engine).await?;
        let machine = Self {
            engine: engine.clone(),
            claim: Some(MachineClaim::take(engine, &name)?),
            name,
            removals: removals.clone(),
        };
        machine.open_with(hosts).await?;
        Ok(machine)
    }

    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    async fn open_with(&self, hosts: &[String]) -> Result<(), Error> {
        let Self { engine, name, .. } = self;
        create_machine(engine, name).await?;
        if !hosts.is_empty() {
            call_engine(&engine.describe_opening(name, hosts)).await?;
        }
        let rules = call_engine(&engine.describe_machine_rules(name)).await?;
        if !opens_only(&rules, name, &list_sites(hosts)) {
            return Err(Error::other(SITES_NOT_LIMITED));
        }
        Ok(())
    }
}

impl Drop for SandboxMachine {
    fn drop(&mut self) {
        let engine = self.engine.clone();
        let name = self.name.clone();
        let claim = self.claim.take();
        self.removals.begin(async move {
            let keeping = keep_renewed_account(&engine, &name).await;
            if let Err(problem) = keeping {
                log_login_not_renewed(&problem);
            }
            let removal = engine.describe_removal(&name);
            if let Err(problem) = call_engine(&removal).await {
                log_machine_removal_failure(&problem);
            }
            drop(claim);
        });
    }
}

pub async fn open_sandbox(
    sandbox: AgentSandbox,
    task_folder: &Path,
    removals: &MachineRemovals,
) -> Result<(AgentSandbox, Option<SandboxMachine>), Error> {
    if sandbox.kind != SandboxKind::Container {
        return Ok((sandbox, None));
    }
    let engine = &sandbox.engine;
    let machine = SandboxMachine::create(
        engine,
        name_run_sandbox(task_folder),
        &sandbox.allowed_hosts,
        removals,
    )
    .await?;
    let name = machine.name().to_owned();
    let mut environment = sandbox.environment.clone();
    if let Some(login) = &engine.login {
        let secret = read_login(engine, login).await?;
        match login.form {
            LoginForm::Account => {
                write_note(engine, &name, ACCOUNT_NOTE, &secret).await?;
            }
            LoginForm::Token => {
                let variable = LONG_LIVED_TOKEN_VARIABLE.to_owned();
                environment.insert(variable, secret.to_string());
            }
            LoginForm::ApiKey => {
                let variable = API_KEY_VARIABLE.to_owned();
                environment.insert(variable, secret.to_string());
            }
        }
    }
    let exports = describe_exports(&environment).map_err(Error::other)?;
    write_note(engine, &name, ENVIRONMENT_NOTE, &exports).await?;
    let opened = AgentSandbox {
        machine: Some(name),
        ..sandbox
    };
    Ok((opened, Some(machine)))
}
