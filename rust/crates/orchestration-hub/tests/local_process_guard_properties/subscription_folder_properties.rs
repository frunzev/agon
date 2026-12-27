use std::path::{Path, PathBuf};

use orchestration_core::agent_subscription::{
    ExtraSubscription, ExtraSubscriptionNumber,
};
use orchestration_core::workflow::AgentKind;
use orchestration_hub::local_process_guard::guard_local_process;
use orchestration_hub::subscription_folders::{
    build_subscription_environment, locate_subscription_folder,
};
use proptest::prelude::*;
use proptest::sample::select;
use proptest::test_runner::{Config, TestRunner};

use super::agent_file_properties::rerun_with_agents;
use super::guarded_command::GuardedCommand;
use super::guarded_folders::{command_of, prepare_folders, to_case_error};
use crate::TestResult;
use crate::restricted_rerun::is_restricted;

const GUARD_CASES: u32 = 12;
const AGENTS: [SubscribedAgent; 3] = [
    SubscribedAgent {
        kind: AgentKind::ClaudeCode,
        program: "claude",
        folder_variable: "CLAUDE_CONFIG_DIR",
        home_folder: ".claude",
        settings: "settings.json",
    },
    SubscribedAgent {
        kind: AgentKind::Codex,
        program: "codex",
        folder_variable: "CODEX_HOME",
        home_folder: ".codex",
        settings: "config.toml",
    },
    SubscribedAgent {
        kind: AgentKind::GeminiCli,
        program: "gemini",
        folder_variable: "GEMINI_CLI_HOME",
        home_folder: ".gemini",
        settings: ".gemini/settings.json",
    },
];

#[derive(Clone, Copy, Debug)]
struct SubscribedAgent {
    kind: AgentKind,
    program: &'static str,
    folder_variable: &'static str,
    home_folder: &'static str,
    settings: &'static str,
}

fn any_number() -> impl Strategy<Value = ExtraSubscriptionNumber> {
    (2_u32..9).prop_filter_map("two and up", |number| {
        ExtraSubscriptionNumber::try_from(number).ok()
    })
}

fn check_own_folder_only(
    agent: SubscribedAgent,
    number: ExtraSubscriptionNumber,
    other_number: ExtraSubscriptionNumber,
    file_name: &str,
) -> Result<(), TestCaseError> {
    let folders = prepare_folders("home", 0).map_err(to_case_error)?;
    let runner_data = &folders.guard.private_folders[0];
    let own = ExtraSubscription {
        agent: agent.kind,
        number,
    };
    let other = ExtraSubscription {
        agent: agent.kind,
        number: other_number,
    };
    let own_folder = locate_subscription_folder(runner_data, own);
    let other_folder = locate_subscription_folder(runner_data, other);
    let mut command = command_of(agent.program, &[]);
    command.environment =
        build_subscription_environment(agent.kind, &own_folder);

    let guarded =
        guard_local_process(&command, &folders.mounts, &folders.guard)
            .map_err(to_case_error)?;

    let guarded = GuardedCommand::parse(&guarded)
        .ok_or_else(|| to_case_error("the profile is unreadable"))?;
    prop_assert!(guarded.can_change(&own_folder.join(file_name)));
    prop_assert!(!guarded.can_change(&own_folder.join(agent.settings)));
    let first_file =
        folders.guard.home.join(agent.home_folder).join(file_name);
    for foreign_file in [
        first_file,
        folders.guard.home.join(".claude.json"),
        runner_data.join(file_name),
    ] {
        prop_assert!(!guarded.can_read(&foreign_file));
        prop_assert!(!guarded.can_change(&foreign_file));
    }
    let reads_other = guarded.can_read(&other_folder.join(file_name));
    prop_assert_eq!(reads_other, number == other_number);
    Ok(())
}

#[test]
fn test_allow_subscription_files_property_opens_only_the_own_folder()
-> TestResult {
    if !is_restricted() {
        return rerun_with_agents(
            "local_process_guard_properties::subscription_folder_properties::\
             test_allow_subscription_files_property_\
             opens_only_the_own_folder",
        );
    }
    let cases = (
        select(AGENTS.to_vec()),
        any_number(),
        any_number(),
        "[a-z]{1,12}-own",
    );
    let mut runner = TestRunner::new(Config::with_cases(GUARD_CASES));
    runner.run(&cases, |(agent, number, other_number, file_name)| {
        check_own_folder_only(agent, number, other_number, &file_name)
    })?;
    Ok(())
}

proptest! {
    #[test]
    fn test_locate_subscription_folder_property_each_has_its_own(
        first in (select(AGENTS.to_vec()), any_number()),
        second in (select(AGENTS.to_vec()), any_number()),
        data_directory in "/[a-z]{1,8}/[a-z]{1,8}",
    ) {
        let data_directory = PathBuf::from(data_directory);
        let mut located = Vec::new();
        for (agent, number) in [first, second] {
            let agent = agent.kind;
            let subscription = ExtraSubscription { agent, number };
            let folder =
                locate_subscription_folder(&data_directory, subscription);
            located.push(folder);
        }

        let is_same = first.0.kind == second.0.kind && first.1 == second.1;
        prop_assert_eq!(located[0] == located[1], is_same);
        prop_assert!(located[0].starts_with(&data_directory));
    }

    #[test]
    fn test_build_subscription_environment_property_blanks_every_key(
        agent in select(AGENTS.to_vec()),
        folder in "/[a-z]{1,8}/[a-z]{1,8}",
    ) {
        let mut environment =
            build_subscription_environment(agent.kind, Path::new(&folder));

        let named_folder = environment.remove(agent.folder_variable);
        prop_assert_eq!(named_folder, Some(folder));
        prop_assert!(!environment.is_empty());
        for (variable, key) in environment {
            prop_assert!(key.is_empty(), "{variable}");
        }
    }
}
