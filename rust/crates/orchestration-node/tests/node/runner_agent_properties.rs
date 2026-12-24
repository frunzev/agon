use orchestration_core::agent_place::AgentPlace;
use orchestration_core::runner_agents::AgentLoginState;
use orchestration_core::workflow::AgentKind;
use orchestration_node::agent_login::{LocalLogins, list_key_variables};
use orchestration_node::runner_bridge::list_runner_agents;
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::{select, subsequence};

const AGENTS: [AgentKind; 3] = [
    AgentKind::ClaudeCode,
    AgentKind::Codex,
    AgentKind::GeminiCli,
];
const PLACES: [AgentPlace; 2] =
    [AgentPlace::LocalProcess, AgentPlace::Container];

fn any_state() -> impl Strategy<Value = AgentLoginState> {
    select(vec![
        AgentLoginState::LoggedIn,
        AgentLoginState::NotLoggedIn,
        AgentLoginState::NotInstalled,
        AgentLoginState::Unknown,
    ])
}

fn any_logins() -> impl Strategy<Value = LocalLogins> {
    (any_state(), any_state(), any_state()).prop_map(
        |(claude_code, codex, gemini_cli)| LocalLogins {
            claude_code,
            codex,
            gemini_cli,
        },
    )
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
        let listed = list_runner_agents(&offers, logins, &[]);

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

        for entry in list_runner_agents(&offers, logins, &variables) {
            prop_assert_eq!(entry.state, logins.state_of(entry.agent));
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
            list_runner_agents(&[AgentPlace::Container], logins, &variables);

        for entry in listed {
            let is_logged_in = entry.state == AgentLoginState::LoggedIn;
            prop_assert_eq!(is_logged_in, entry.agent == agent);
        }
    }
}
