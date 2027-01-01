use std::collections::BTreeMap;
use std::io::Error;

use chrono::Utc;
use tokio::sync::Mutex;

use super::engine_calls::call_engine;
use super::engine_start::{ensure_nothing_is_lent, start_engine};
use super::machine_creation::create_machine;
use super::machine_notes::{ACCOUNT_NOTE, LOGIN_NOTE, read_note, write_note};
use crate::agents::shared::{
    KeptLogin, LoginForm, LoginOwner, SandboxEngine, check_account,
};
use crate::tasks::log_machine_removal_failure;

pub(super) static LOGIN_TURN: Mutex<()> = Mutex::const_new(());

pub async fn list_kept_logins(
    engine: &SandboxEngine,
) -> Result<Vec<KeptLogin>, Error> {
    let mut newest_logins: BTreeMap<String, KeptLogin> = BTreeMap::new();
    for login in list_all_logins(engine).await? {
        let label = login.owner.label();
        let is_newest = newest_logins
            .get(&label)
            .is_none_or(|known| known.kept_at < login.kept_at);
        if is_newest {
            newest_logins.insert(label, login);
        }
    }
    Ok(newest_logins.into_values().collect())
}

pub async fn keep_secret(
    engine: &SandboxEngine,
    owner: LoginOwner,
    form: LoginForm,
    secret: &str,
) -> Result<(), Error> {
    let _only_change = LOGIN_TURN.lock().await;
    let mut earlier_logins = list_all_logins(engine).await?;
    earlier_logins.retain(|login| login.owner == owner);
    let kept_at = choose_later_time(&earlier_logins);
    let login = KeptLogin {
        owner,
        form,
        kept_at,
    };

    let name = login.sandbox_name();
    if let Err(problem) = store_login(engine, &login, secret).await {
        let removal = engine.describe_removal(&name);
        if let Err(problem) = call_engine(&removal).await {
            log_machine_removal_failure(&problem);
        }
        return Err(problem);
    }
    for earlier_login in earlier_logins {
        remove_login(engine, &earlier_login).await?;
    }
    Ok(())
}

pub async fn keep_account(
    engine: &SandboxEngine,
    owner: LoginOwner,
    machine: &str,
) -> Result<(), Error> {
    let returned = read_note(engine, machine, ACCOUNT_NOTE).await?;
    let account = check_account(&returned).map_err(Error::other)?;
    keep_secret(engine, owner, LoginForm::Account, &account).await
}

pub async fn forget_logins(
    engine: &SandboxEngine,
    owner: LoginOwner,
) -> Result<(), Error> {
    let _only_change = LOGIN_TURN.lock().await;
    for login in list_all_logins(engine).await? {
        if login.owner == owner {
            remove_login(engine, &login).await?;
        }
    }
    Ok(())
}

async fn remove_login(
    engine: &SandboxEngine,
    login: &KeptLogin,
) -> Result<(), Error> {
    let removal = engine.describe_removal(&login.sandbox_name());
    call_engine(&removal).await?;
    Ok(())
}

async fn store_login(
    engine: &SandboxEngine,
    login: &KeptLogin,
    secret: &str,
) -> Result<(), Error> {
    let name = login.sandbox_name();
    let note = match login.form {
        LoginForm::Account => ACCOUNT_NOTE,
        LoginForm::Token | LoginForm::ApiKey => LOGIN_NOTE,
    };
    ensure_nothing_is_lent(engine).await?;
    create_machine(engine, &name).await?;
    write_note(engine, &name, note, secret).await?;
    call_engine(&engine.describe_stop(&name)).await?;
    Ok(())
}

async fn list_all_logins(
    engine: &SandboxEngine,
) -> Result<Vec<KeptLogin>, Error> {
    start_engine(engine).await?;
    let names = call_engine(&engine.describe_machine_search()).await?;
    Ok(names.lines().filter_map(KeptLogin::read_name).collect())
}

fn choose_later_time(earlier_logins: &[KeptLogin]) -> u64 {
    let latest = earlier_logins.iter().map(|login| login.kept_at).max();
    let now = u64::try_from(Utc::now().timestamp()).unwrap_or_default();
    latest.map_or(now, |latest| now.max(latest.saturating_add(1)))
}
