use std::io::Error;

use chrono::Utc;
use zeroize::Zeroizing;

use super::engine_calls::call_engine;
use super::engine_start::ensure_nothing_is_lent;
use super::kept_logins::LOGIN_TURN;
use super::machine_notes::{ACCOUNT_NOTE, LOGIN_NOTE, read_note};
use super::site_opening::open_sites;
use crate::agents::shared::{
    AccountState, KeptLogin, LoginForm, LoginOwner, SandboxEngine,
    describe_subscription, lend_account, read_account_state,
};
use crate::tasks::log_login_not_renewed;

const RENEWAL_SCRIPT: &str = include_str!("renew_account.sh");
const RENEWAL_HOST: &str = "auth.openai.com";
const NOT_RENEWED: &str = "the login was not renewed";

pub(super) async fn lend_login(
    engine: &SandboxEngine,
    login: &KeptLogin,
) -> Result<Zeroizing<String>, Error> {
    let _only_use = LOGIN_TURN.lock().await;
    let machine = login.sandbox_name();
    let lending = match login.form {
        LoginForm::Account => lend_fresh_account(engine, login).await,
        LoginForm::Token | LoginForm::ApiKey => {
            read_note(engine, &machine, LOGIN_NOTE).await
        }
    };
    call_engine(&engine.describe_stop(&machine)).await?;
    lending
}

async fn lend_fresh_account(
    engine: &SandboxEngine,
    login: &KeptLogin,
) -> Result<Zeroizing<String>, Error> {
    let machine = login.sandbox_name();
    let mut account = read_note(engine, &machine, ACCOUNT_NOTE).await?;
    if find_state(&account)? != AccountState::Lasting {
        let renewal = renew_account(engine, &machine).await;
        let renewed = read_note(engine, &machine, ACCOUNT_NOTE).await?;
        if let Err(problem) = renewal {
            log_login_not_renewed(&problem);
        } else if renewed == account {
            log_login_not_renewed(&Error::other(NOT_RENEWED));
        }
        account = renewed;
    }
    if find_state(&account)? == AccountState::Ended {
        let LoginOwner {
            agent,
            subscription,
        } = login.owner;
        let name = describe_subscription(agent, subscription);
        return Err(Error::other(format!(
            "the login of {name} ran out; log in to {name} again"
        )));
    }
    let lent = lend_account(&account).map_err(Error::other)?;
    Ok(Zeroizing::new(lent))
}

fn find_state(account: &str) -> Result<AccountState, Error> {
    read_account_state(account, Utc::now()).map_err(Error::other)
}

async fn renew_account(
    engine: &SandboxEngine,
    machine: &str,
) -> Result<(), Error> {
    ensure_nothing_is_lent(engine).await?;
    open_sites(engine, machine, &[RENEWAL_HOST.to_owned()]).await?;
    let renewing = engine.describe_script(machine, RENEWAL_SCRIPT, &[]);
    call_engine(&renewing).await?;
    Ok(())
}
