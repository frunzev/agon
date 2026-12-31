use std::collections::BTreeMap;
use std::fs;

use agon_modules::agents::{
    AgentChoice, AgentKind, AgentSandbox, ContainerNetwork,
    ExtraSubscriptionNumber, SandboxKind, SubscriptionProblem,
    build_subscription_environment, enter_subscription, locate_removal_mark,
    locate_subscription_folder,
};
use proptest::option;
use proptest::prelude::*;
use proptest::sample::select;
use tokio::runtime::Runtime;

use crate::support::runner::fake_agent::test_container;
use crate::support::runner::support::to_case_error;

const SHARED_KEYS: [&str; 3] =
    ["ANTHROPIC_API_KEY", "CODEX_API_KEY", "GEMINI_API_KEY"];

fn any_choice() -> impl Strategy<Value = AgentChoice> {
    let agent = select(vec![
        AgentKind::ClaudeCode,
        AgentKind::Codex,
        AgentKind::GeminiCli,
    ]);
    let number = (2_u32..99).prop_filter_map("two and up", |number| {
        ExtraSubscriptionNumber::try_from(number).ok()
    });
    (agent, option::of(number)).prop_map(|(agent, subscription)| AgentChoice {
        subscription,
        ..AgentChoice::plain(agent)
    })
}

fn sandbox_with_keys(key: &str) -> AgentSandbox {
    let mut environment = BTreeMap::new();
    for variable in SHARED_KEYS {
        environment.insert(variable.to_owned(), key.to_owned());
    }
    AgentSandbox {
        kind: SandboxKind::LocalProcess,
        container: test_container(),
        allowed_hosts: Vec::new(),
        environment,
        network: ContainerNetwork::Closed,
    }
}

proptest! {
    #[test]
    fn test_enter_on_this_computer_property_a_run_gets_only_its_own_login(
        choice in any_choice(),
        has_folder in any::<bool>(),
        is_removed in any::<bool>(),
        key in "[a-z]{4,12}",
    ) {
        let runner_data = tempfile::tempdir().map_err(to_case_error)?;
        let subscription = choice.extra_subscription();
        let folder = subscription.map(|subscription| {
            locate_subscription_folder(runner_data.path(), subscription)
        });
        if let Some(folder) = folder.as_ref().filter(|_folder| has_folder) {
            fs::create_dir_all(folder).map_err(to_case_error)?;
        }
        if is_removed {
            let mark = locate_removal_mark(runner_data.path(), choice.agent);
            let marks = mark.parent().unwrap_or(runner_data.path());
            fs::create_dir_all(marks).map_err(to_case_error)?;
            fs::write(mark, "").map_err(to_case_error)?;
        }
        let sandbox = sandbox_with_keys(&key);

        let entering =
            enter_subscription(sandbox.clone(), &choice, runner_data.path());
        let entered = Runtime::new().map_err(to_case_error)?.block_on(entering);

        let is_logged_out =
            matches!(entered, Err(SubscriptionProblem::NotLoggedIn(_)));
        let Some(folder) = folder else {
            prop_assert_eq!(is_logged_out, is_removed);
            prop_assert!(is_removed || entered.is_ok_and(|kept| kept == sandbox));
            return Ok(());
        };
        if !has_folder {
            prop_assert!(is_logged_out);
            return Ok(());
        }
        let environment = entered.map_err(to_case_error)?.environment;
        for (variable, expected) in
            build_subscription_environment(choice.agent, &folder)
        {
            prop_assert_eq!(environment.get(&variable), Some(&expected));
        }
    }
}
