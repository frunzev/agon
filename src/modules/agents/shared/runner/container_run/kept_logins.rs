use std::collections::BTreeMap;
use std::io::Error;
use std::path::Path;

use chrono::Utc;

use super::engine_commands::{run_engine_command, run_engine_with_input};
use crate::agents::shared::{
    AgentSandbox, LoginForm, LoginKeeping, LoginOwner, LoginVolume,
    describe_login_creation, describe_login_keeping, describe_login_search,
    describe_volume_removal, describe_volume_search,
};

pub async fn list_kept_logins(
    sandbox: &AgentSandbox,
    runner_data: &Path,
) -> Result<Vec<LoginVolume>, Error> {
    let mut newest_logins: BTreeMap<String, LoginVolume> = BTreeMap::new();
    for login in list_login_volumes(sandbox, runner_data).await? {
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
    sandbox: &AgentSandbox,
    runner_data: &Path,
    owner: LoginOwner,
    form: LoginForm,
    secret: &str,
) -> Result<(), Error> {
    let keeping = LoginKeeping::GivenText;
    let new_login = NewLogin {
        owner,
        form,
        keeping,
    };
    keep_login(sandbox, runner_data, new_login, secret).await
}

pub async fn keep_account(
    sandbox: &AgentSandbox,
    runner_data: &Path,
    owner: LoginOwner,
    home_volume: &str,
) -> Result<(), Error> {
    let new_login = NewLogin {
        owner,
        form: LoginForm::Account,
        keeping: LoginKeeping::NewAccount { home_volume },
    };
    keep_login(sandbox, runner_data, new_login, "").await
}

pub(super) async fn keep_renewed_account(
    sandbox: &AgentSandbox,
    home_volume: &str,
) -> Result<(), Error> {
    let login = sandbox.container.login.as_ref();
    let Some(login) = login.filter(|login| login.form == LoginForm::Account)
    else {
        return Ok(());
    };
    let keeping = LoginKeeping::RenewedAccount { home_volume };
    let command = describe_login_keeping(&sandbox.container, login, keeping);
    run_engine_with_input(sandbox, &command, b"").await?;
    Ok(())
}

pub async fn forget_logins(
    sandbox: &AgentSandbox,
    runner_data: &Path,
    owner: LoginOwner,
) -> Result<(), Error> {
    for login in list_login_volumes(sandbox, runner_data).await? {
        if login.owner == owner {
            remove_volume(sandbox, &login.volume_name()).await?;
        }
    }
    Ok(())
}

async fn remove_volume(
    sandbox: &AgentSandbox,
    volume: &str,
) -> Result<(), Error> {
    let removal = describe_volume_removal(sandbox.container.engine, volume);
    run_engine_command(sandbox, &removal).await?;
    Ok(())
}

pub(super) async fn remove_home(
    sandbox: &AgentSandbox,
    home_volume: &str,
) -> Result<(), Error> {
    let search = describe_volume_search(sandbox.container.engine, home_volume);
    let found = run_engine_command(sandbox, &search).await?;
    if found.lines().any(|volume| volume == home_volume) {
        remove_volume(sandbox, home_volume).await?;
    }
    Ok(())
}

#[derive(Clone, Copy)]
struct NewLogin<'login> {
    owner: LoginOwner,
    form: LoginForm,
    keeping: LoginKeeping<'login>,
}

async fn keep_login(
    sandbox: &AgentSandbox,
    runner_data: &Path,
    new_login: NewLogin<'_>,
    input: &str,
) -> Result<(), Error> {
    let NewLogin {
        owner,
        form,
        keeping,
    } = new_login;
    let mut earlier_logins = list_login_volumes(sandbox, runner_data).await?;
    earlier_logins.retain(|login| login.owner == owner);
    let kept_at = choose_later_time(&earlier_logins);
    let login = LoginVolume::name_new(owner, form, kept_at);

    let container = &sandbox.container;
    let creation =
        describe_login_creation(container.engine, &login, runner_data);
    run_engine_command(sandbox, &creation).await?;
    let command = describe_login_keeping(container, &login, keeping);
    let kept = run_engine_with_input(sandbox, &command, input.as_bytes());
    if let Err(problem) = kept.await {
        remove_volume(sandbox, &login.volume_name()).await?;
        return Err(problem);
    }
    for earlier_login in earlier_logins {
        remove_volume(sandbox, &earlier_login.volume_name()).await?;
    }
    Ok(())
}

fn choose_later_time(earlier_logins: &[LoginVolume]) -> u64 {
    let latest = earlier_logins.iter().map(|login| login.kept_at).max();
    let now = u64::try_from(Utc::now().timestamp()).unwrap_or_default();
    latest.map_or(now, |latest| now.max(latest.saturating_add(1)))
}

async fn list_login_volumes(
    sandbox: &AgentSandbox,
    runner_data: &Path,
) -> Result<Vec<LoginVolume>, Error> {
    let engine = sandbox.container.engine;
    let search = describe_login_search(engine, runner_data);
    let found_volumes = run_engine_command(sandbox, &search).await?;
    Ok(found_volumes
        .lines()
        .filter_map(LoginVolume::read_name)
        .collect())
}
