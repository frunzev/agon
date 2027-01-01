use std::path::Path;

use agon_modules::agents::{
    LoginForm, LoginOwner, MachineRemovals, forget_logins, keep_secret,
    list_kept_logins, open_sandbox,
};
use proptest::collection::vec;
use proptest::prelude::*;
use tokio::task::JoinSet;

use super::kept_login_properties::any_owner;
use super::sandbox_desk::{
    Desk, ENGINE_CASES, TASK_FOLDER, any_secret, prepare_desk,
};
use crate::support::property_failure::fail;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(ENGINE_CASES))]

    #[test]
    fn test_keep_secret_property_only_the_last_login_of_an_owner_stays(
        owner in any_owner(),
        other_owner in any_owner(),
        first_secret in any_secret(),
        last_secret in any_secret(),
    ) {
        prop_assume!(owner != other_owner);
        let desk = prepare_desk().map_err(fail)?;
        let Desk { engine, runtime, .. } = &desk;
        let form = LoginForm::Token;
        for (owner, secret) in [
            (owner, &first_secret),
            (other_owner, &first_secret),
            (owner, &last_secret),
        ] {
            let keeping = keep_secret(engine, owner, form, secret);
            runtime.block_on(keeping).map_err(fail)?;
        }

        let find_secret = |wanted: LoginOwner| {
            desk.read_logins().map(|logins| {
                logins
                    .into_iter()
                    .find(|(login, _secret)| login.owner == wanted)
                    .map(|(_login, secret)| secret)
            })
        };
        prop_assert_eq!(find_secret(owner).map_err(fail)?, Some(last_secret.clone()));
        prop_assert_eq!(
            find_secret(other_owner).map_err(fail)?,
            Some(first_secret.clone())
        );
        let machines = desk.simulated.list_machines().map_err(fail)?;
        prop_assert_eq!(machines.len(), 2);
        prop_assert!(!desk.is_ever_told(&first_secret).map_err(fail)?);
        prop_assert!(!desk.is_ever_told(&last_secret).map_err(fail)?);

        runtime.block_on(forget_logins(engine, owner)).map_err(fail)?;

        prop_assert_eq!(find_secret(owner).map_err(fail)?, None);
        let other_secret = find_secret(other_owner).map_err(fail)?;
        prop_assert_eq!(other_secret, Some(first_secret));
    }

    #[test]
    fn test_keep_secret_property_changes_at_the_same_time_lose_no_login(
        owner in any_owner(),
        secrets in vec(any_secret(), 2..4),
    ) {
        let desk = prepare_desk().map_err(fail)?;
        let Desk { engine, runtime, .. } = &desk;
        let form = LoginForm::Token;

        let endings = runtime.block_on(async {
            let mut changes = JoinSet::new();
            for secret in secrets.clone() {
                let engine = engine.clone();
                changes.spawn(async move {
                    keep_secret(&engine, owner, form, &secret).await
                });
            }
            changes.join_all().await
        });

        for ending in endings {
            ending.map_err(fail)?;
        }
        let logins = desk.read_logins().map_err(fail)?;
        prop_assert_eq!(logins.len(), 1);
        prop_assert!(secrets.contains(&logins[0].1));
        let machines = desk.simulated.list_machines().map_err(fail)?;
        prop_assert_eq!(machines.len(), 1);
    }

    #[test]
    fn test_open_sandbox_property_tasks_may_share_a_login_at_once(
        owner in any_owner(),
        secret in any_secret(),
        task_count in 2_usize..4,
    ) {
        let desk = prepare_desk().map_err(fail)?;
        let Desk { engine, runtime, .. } = &desk;
        let keeping = keep_secret(engine, owner, LoginForm::Token, &secret);
        runtime.block_on(keeping).map_err(fail)?;
        let logins = runtime.block_on(list_kept_logins(engine));
        let login = logins.map_err(fail)?.pop();
        let mut sandbox = desk.sandbox(&[], "made-up");
        sandbox.engine.login = login;
        let removals = MachineRemovals::default();

        let endings = runtime.block_on(async {
            let mut openings = JoinSet::new();
            for _task in 0..task_count {
                let sandbox = sandbox.clone();
                let removals = removals.clone();
                openings.spawn(async move {
                    let folder = Path::new(TASK_FOLDER);
                    let opening = open_sandbox(sandbox, folder, &removals);
                    opening.await.map(|_closed_again| ())
                });
            }
            let endings = openings.join_all().await;
            removals.wait_until_done().await;
            endings
        });

        for ending in endings {
            ending.map_err(fail)?;
        }
        prop_assert!(!desk.is_ever_told(&secret).map_err(fail)?);
    }
}
