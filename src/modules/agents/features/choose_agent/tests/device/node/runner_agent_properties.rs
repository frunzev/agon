use std::collections::BTreeSet;

use agon_modules::agents::{
    AgentKind, AgentLoginState, AgentPlace, CheckedLogins,
    ExtraSubscriptionNumber, KeptLogin, LocalLogins, LoginForm, LoginOwner,
    list_key_variables, list_runner_agents,
};
use proptest::collection::{btree_set, vec};
use proptest::option;
use proptest::prelude::*;
use proptest::sample::{select, subsequence};

const AGENTS: [AgentKind; 3] = [
    AgentKind::ClaudeCode,
    AgentKind::Codex,
    AgentKind::GeminiCli,
];
const PLACES: [AgentPlace; 2] =
    [AgentPlace::LocalProcess, AgentPlace::Container];

const KEPT_AT: u64 = 1_900_000_000;

fn any_state() -> impl Strategy<Value = AgentLoginState> {
    select(vec![
        AgentLoginState::LoggedIn,
        AgentLoginState::NotLoggedIn,
        AgentLoginState::NotInstalled,
        AgentLoginState::Unknown,
    ])
}

fn any_logins() -> impl Strategy<Value = CheckedLogins> {
    (any_state(), any_state(), any_state()).prop_map(
        |(claude_code, codex, gemini_cli)| CheckedLogins {
            logins: LocalLogins {
                claude_code,
                codex,
                gemini_cli,
            },
            extra_logins: Vec::new(),
            kept_logins: None,
        },
    )
}

fn any_owners() -> impl Strategy<Value = BTreeSet<(usize, Option<u32>)>> {
    btree_set((0..AGENTS.len(), option::of(2_u32..5)), 0..6)
}

fn keep_login(owner: (usize, Option<u32>)) -> KeptLogin {
    let (agent_index, number) = owner;
    let owner = LoginOwner {
        agent: AGENTS[agent_index],
        subscription: number
            .and_then(|number| ExtraSubscriptionNumber::try_from(number).ok()),
    };
    KeptLogin {
        owner,
        form: LoginForm::Account,
        kept_at: KEPT_AT,
    }
}

fn any_offers() -> impl Strategy<Value = Vec<AgentPlace>> {
    subsequence(PLACES.to_vec(), 0..=PLACES.len())
}

proptest! {
    #[test]
    fn test_list_runner_agents_property_names_each_agent_once_per_place(
        offers in any_offers(),
        logins in any_logins(),
    ) {
        let listed = list_runner_agents(&offers, &logins, &[]);

        prop_assert_eq!(listed.len(), offers.len() * AGENTS.len());
        for place in &offers {
            for agent in AGENTS {
                let count = listed
                    .iter()
                    .filter(|entry| entry.agent == agent)
                    .filter(|entry| entry.place == *place)
                    .count();
                prop_assert_eq!(count, 1);
            }
        }
    }

    #[test]
    fn test_state_of_property_this_computer_shows_the_known_logins(
        logins in any_logins(),
        variables in vec("[A-Z_]{3,20}", 0..4),
    ) {
        let offers = [AgentPlace::LocalProcess];

        for entry in list_runner_agents(&offers, &logins, &variables) {
            let expected = logins.logins.state_of(entry.agent);
            prop_assert_eq!(entry.state, expected);
        }
    }

    #[test]
    fn test_list_key_variables_property_a_key_logs_in_only_its_agent(
        logins in any_logins(),
        agent in select(AGENTS.to_vec()),
        position in any::<prop::sample::Index>(),
    ) {
        let key = *position.get(list_key_variables(agent));
        let variables = [key.to_owned()];

        let listed =
            list_runner_agents(&[AgentPlace::Container], &logins, &variables);

        for entry in listed {
            let is_logged_in = entry.state == AgentLoginState::LoggedIn;
            prop_assert_eq!(is_logged_in, entry.agent == agent);
        }
    }

    #[test]
    fn test_find_container_login_property_shows_only_logins_in_the_sandbox(
        logins in any_logins(),
        owners in any_owners(),
    ) {
        let mut kept_logins = Vec::new();
        for owner in owners {
            kept_logins.push(keep_login(owner));
        }
        let mut checked = logins;
        checked.kept_logins = Some(kept_logins.clone());

        let listed =
            list_runner_agents(&[AgentPlace::Container], &checked, &[]);

        for entry in &listed {
            let is_kept = kept_logins.iter().any(|kept| {
                kept.owner.agent == entry.agent
                    && kept.owner.subscription == entry.subscription
            });
            let expected = if is_kept {
                AgentLoginState::LoggedIn
            } else {
                AgentLoginState::NotLoggedIn
            };
            prop_assert_eq!(entry.state, expected);
            prop_assert_eq!(entry.place, AgentPlace::Container);
        }
        for kept in kept_logins {
            let shown = listed.iter().filter(|entry| {
                kept.owner.agent == entry.agent
                    && kept.owner.subscription == entry.subscription
            });
            prop_assert_eq!(shown.count(), 1);
        }
    }

    #[test]
    fn test_find_container_login_property_an_unread_sandbox_is_unknown(
        logins in any_logins(),
    ) {
        let listed =
            list_runner_agents(&[AgentPlace::Container], &logins, &[]);

        for entry in listed {
            prop_assert_eq!(entry.state, AgentLoginState::Unknown);
        }
    }
}
