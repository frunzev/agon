use std::io::{Error, ErrorKind};
use std::sync::Arc;

use tokio::sync::Mutex;
use tokio::task::JoinSet;

use super::engine_calls::call_engine;
use super::engine_start::start_engine;
use super::kept_logins::rescue_renewed_account;
use super::machine_claim::MachineClaim;
use crate::agents::shared::{
    SandboxEngine, is_builder_sandbox, is_run_sandbox,
};
use crate::tasks::{log_login_not_renewed, log_machine_removal_failure};

pub async fn remove_leftover_machines(engine: &SandboxEngine) {
    if let Err(problem) = remove_unclaimed_machines(engine).await {
        log_machine_removal_failure(&problem);
    }
}

async fn remove_unclaimed_machines(
    engine: &SandboxEngine,
) -> Result<(), Error> {
    start_engine(engine).await?;
    let names = call_engine(&engine.describe_machine_search()).await?;
    let mut removals = JoinSet::new();
    let rescue_turn = Arc::new(Mutex::new(()));
    for name in names.lines() {
        if is_run_sandbox(name) || is_builder_sandbox(name) {
            removals.spawn(remove_unclaimed_machine(
                engine.clone(),
                name.to_owned(),
                Arc::clone(&rescue_turn),
            ));
        }
    }
    for removal in removals.join_all().await {
        if let Err(problem) = removal {
            log_machine_removal_failure(&problem);
        }
    }
    Ok(())
}

async fn remove_unclaimed_machine(
    engine: SandboxEngine,
    name: String,
    rescue_turn: Arc<Mutex<()>>,
) -> Result<(), Error> {
    let claim = MachineClaim::take(&engine, &name);
    let is_in_use = claim
        .as_ref()
        .is_err_and(|problem| problem.kind() == ErrorKind::WouldBlock);
    if is_in_use {
        return Ok(());
    }
    let _claim = claim?;
    if is_run_sandbox(&name) {
        let _only_rescue = rescue_turn.lock().await;
        let rescue = rescue_renewed_account(&engine, &name).await;
        if let Err(problem) = rescue {
            log_login_not_renewed(&problem);
        }
    }
    call_engine(&engine.describe_removal(&name)).await?;
    Ok(())
}
