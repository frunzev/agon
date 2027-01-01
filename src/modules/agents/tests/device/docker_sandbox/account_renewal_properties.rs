use std::io::Error;
use std::path::Path;

use agon_modules::agents::{
    AgentKind, LoginForm, LoginOwner, MachineRemovals, SandboxMachine,
    keep_secret, list_kept_logins, open_sandbox,
};
use chrono::Utc;
use proptest::prelude::*;
use serde_json::Value;

use super::lent_account_properties::describe_account;
use super::sandbox_desk::{Desk, TASK_FOLDER, prepare_desk};
use crate::support::property_failure::fail;

const RENEWAL_CASES: u32 = 8;
const ACCOUNT_NOTE: &str = ".codex/auth.json";
const RENEWAL_SITE: &str = "auth.openai.com:443";
const KEPT: &str = "kept";
const RENEWED: &str = "renewed";
const STRANGER: &str = "stranger";
const A_DAY: i64 = 86_400;
const TEN_MINUTES: i64 = 600;
const TEN_DAYS: i64 = 10 * A_DAY;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Provider {
    Renews,
    Refuses,
    NeverAnswers,
}

fn any_provider() -> impl Strategy<Value = Provider> {
    prop_oneof![
        Just(Provider::Renews),
        Just(Provider::Refuses),
        Just(Provider::NeverAnswers),
    ]
}

fn any_lifetime() -> impl Strategy<Value = i64> {
    prop_oneof![
        -A_DAY..TEN_MINUTES - 60,
        TEN_MINUTES + 60..A_DAY - 60,
        A_DAY + 60..TEN_DAYS,
    ]
}

fn write_codex(provider: Provider) -> String {
    let renewing = match provider {
        Provider::Renews => {
            "cp \"$(dirname \"$0\")/renewed.json\" \"$CODEX_HOME/auth.json\"\n\
             echo '{\"id\":1,\"result\":{}}'"
        }
        Provider::Refuses => "echo '{\"error\":{\"code\":1},\"id\":1}'",
        Provider::NeverAnswers => "exit 3",
    };
    format!(
        "#!/bin/sh\n\
         [ \"$1\" = app-server ] || exit 9\n\
         while IFS= read -r question; do\n\
         case $question in\n\
         *'\"initialize\"'*) echo '{{\"id\":0,\"result\":{{}}}}' ;;\n\
         *'\"refreshToken\":true'*)\n{renewing}\n;;\n\
         esac\n\
         done\n"
    )
}

fn write_account(serial: &str, lasts_for: i64) -> String {
    let now = Utc::now();
    let ends_at = Some(now.timestamp() + lasts_for);
    describe_account(serial, ends_at, now).to_string()
}

impl Desk {
    fn read_account(&self, name_start: &str) -> Result<String, Error> {
        let mut machines = self.simulated.list_machines()?;
        machines.retain(|machine| machine.name.starts_with(name_start));
        let machine = machines.pop().ok_or(Error::other("no machine"))?;
        std::fs::read_to_string(machine.home.join(ACCOUNT_NOTE))
    }

    fn open_with_login(
        &self,
        removals: &MachineRemovals,
    ) -> Result<Option<SandboxMachine>, Error> {
        let engine = &self.engine;
        let logins = self.runtime.block_on(list_kept_logins(engine))?;
        let mut sandbox = self.sandbox(&[], "made-up");
        sandbox.engine.login = logins.first().copied();
        let folder = Path::new(TASK_FOLDER);
        let opening = open_sandbox(sandbox, folder, removals);
        let (_opened, machine) = self.runtime.block_on(opening)?;
        Ok(machine)
    }
}

fn prepare_login(
    provider: Provider,
    lasts_for: i64,
) -> Result<(Desk, String), Error> {
    let desk = prepare_desk()?;
    desk.plant_program("codex", &write_codex(provider))?;
    let renewed = write_account(RENEWED, TEN_DAYS);
    desk.plant_program("renewed.json", &renewed)?;
    let owner = LoginOwner {
        agent: AgentKind::Codex,
        subscription: None,
    };
    let kept = write_account(KEPT, lasts_for);
    let keeping = keep_secret(&desk.engine, owner, LoginForm::Account, &kept);
    desk.runtime.block_on(keeping)?;
    Ok((desk, kept))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(RENEWAL_CASES))]

    #[test]
    fn test_open_sandbox_property_an_account_is_renewed_only_when_needed(
        provider in any_provider(),
        lasts_for in any_lifetime(),
    ) {
        let (desk, kept) =
            prepare_login(provider, lasts_for).map_err(fail)?;
        let removals = MachineRemovals::default();

        let opening = desk.open_with_login(&removals);

        let needs_renewal = lasts_for < A_DAY;
        let is_renewed = needs_renewal && provider == Provider::Renews;
        let expected = if is_renewed { RENEWED } else { KEPT };
        let now_kept = desk.read_account("login.").map_err(fail)?;
        prop_assert_eq!(now_kept == kept, !is_renewed);
        let kept_token = format!("refresh-{expected}");
        prop_assert!(now_kept.contains(&kept_token));
        let creations = desk.simulated.read_creations().map_err(fail)?;
        let of_login = creations
            .iter()
            .find(|creation| creation.machine.starts_with("login."));
        let opened_sites = of_login.map(|creation| creation.sites.clone());
        let renewal_sites = if needs_renewal {
            vec![RENEWAL_SITE.to_owned()]
        } else {
            Vec::new()
        };
        prop_assert_eq!(opened_sites, Some(renewal_sites));
        if !is_renewed && lasts_for < TEN_MINUTES {
            let problem = opening.err().map(|problem| problem.to_string());
            let problem = problem.unwrap_or_default();
            prop_assert!(problem.contains("log in to Codex again"));
            return Ok(());
        }
        let machine = opening.map_err(fail)?;
        let lent = desk.read_account("run.").map_err(fail)?;
        prop_assert!(!lent.contains("refresh-"));
        prop_assert!(!lent.contains("key-"));
        let lent: Value = serde_json::from_str(&lent).map_err(fail)?;
        let access_token = lent["tokens"]["access_token"].as_str();
        prop_assert!(
            access_token.is_some_and(|token| token.ends_with(expected))
        );
        desk.runtime.block_on(async {
            drop(machine);
            removals.wait_until_done().await;
        });
    }

    #[test]
    fn test_open_sandbox_property_no_agent_changes_the_kept_login(
        planted in prop_oneof![
            (0..TEN_DAYS).prop_map(|lasts_for| {
                write_account(STRANGER, lasts_for)
            }),
            any::<String>(),
        ],
    ) {
        let (desk, kept) =
            prepare_login(Provider::Renews, TEN_DAYS).map_err(fail)?;
        let removals = MachineRemovals::default();
        let machine = desk.open_with_login(&removals).map_err(fail)?;
        let machines = desk.simulated.list_working_machines().map_err(fail)?;
        for machine in machines {
            std::fs::write(machine.home.join(ACCOUNT_NOTE), &planted)
                .map_err(fail)?;
        }

        desk.runtime.block_on(async {
            drop(machine);
            removals.wait_until_done().await;
        });

        prop_assert_eq!(desk.read_account("login.").map_err(fail)?, kept);
        let working = desk.simulated.list_working_machines().map_err(fail)?;
        prop_assert!(working.is_empty());
    }
}
