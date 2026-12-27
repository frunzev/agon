use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::Path;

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

use super::guarded_command::GuardedCommand;
use super::guarded_folders::{
    GuardedFolders, command_of, prepare_folders, to_case_error, write_program,
};

const GUARD_CASES: u32 = 12;
const SUBSCRIPTION_NUMBER: u32 = 2;
const AGENTS: [GuardedAgent; 3] = [
    GuardedAgent {
        kind: AgentKind::ClaudeCode,
        program: "claude",
        own_folder: ".claude",
        settings: "settings.json",
        subscription_settings: "settings.json",
    },
    GuardedAgent {
        kind: AgentKind::Codex,
        program: "codex",
        own_folder: ".codex",
        settings: "config.toml",
        subscription_settings: "config.toml",
    },
    GuardedAgent {
        kind: AgentKind::GeminiCli,
        program: "gemini",
        own_folder: ".gemini",
        settings: "settings.json",
        subscription_settings: ".gemini/settings.json",
    },
];

#[derive(Clone, Copy, Debug)]
struct GuardedAgent {
    kind: AgentKind,
    program: &'static str,
    own_folder: &'static str,
    settings: &'static str,
    subscription_settings: &'static str,
}

fn guard_agent(
    folders: &GuardedFolders,
    agent: GuardedAgent,
    environment: BTreeMap<String, String>,
) -> Result<GuardedCommand, TestCaseError> {
    let programs = folders.root.join("programs");
    write_program(&programs, agent.program).map_err(to_case_error)?;
    let mut command = command_of(agent.program, &[]);
    command.environment = environment;
    let search_path = programs.display().to_string();
    command.environment.insert("PATH".to_owned(), search_path);

    let guarded =
        guard_local_process(&command, &folders.mounts, &folders.guard)
            .map_err(to_case_error)?;
    GuardedCommand::parse(&guarded)
        .ok_or_else(|| to_case_error("the profile is unreadable"))
}

fn check_settings_stay(
    guarded: &GuardedCommand,
    outermost_folder: &Path,
    settings: &Path,
) -> Result<(), TestCaseError> {
    prop_assert!(!guarded.can_change(settings));
    for folder in settings.ancestors().skip(1) {
        prop_assert!(!guarded.can_move(folder), "{}", folder.display());
        if folder == outermost_folder {
            return Ok(());
        }
    }
    Err(to_case_error("the settings are outside their folder"))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(GUARD_CASES))]

    #[test]
    fn test_allow_home_files_property_settings_cannot_be_moved_away(
        agent in select(AGENTS.to_vec()),
        inside in "[a-z]{1,8}-own",
    ) {
        let folders = prepare_folders("home", 0).map_err(to_case_error)?;
        let own_folder = folders.guard.home.join(agent.own_folder);
        fs::create_dir(&own_folder).map_err(to_case_error)?;

        let guarded = guard_agent(&folders, agent, BTreeMap::new())?;

        let settings = own_folder.join(agent.settings);
        check_settings_stay(&guarded, &own_folder, &settings)?;
        prop_assert!(guarded.can_change(&own_folder));
        prop_assert!(guarded.can_change(&own_folder.join(&inside)));
        prop_assert!(guarded.can_move(&own_folder.join(&inside)));
    }

    #[test]
    fn test_allow_home_files_property_linked_settings_cannot_be_replaced(
        agent in select(AGENTS.to_vec()),
        kept_name in "[a-z]{1,8}-kept",
        is_folder_linked in any::<bool>(),
    ) {
        let folders = prepare_folders("home", 0).map_err(to_case_error)?;
        let home = &folders.guard.home;
        let kept_folder = home.join(&kept_name);
        fs::create_dir(&kept_folder).map_err(to_case_error)?;
        let kept_settings = kept_folder.join("kept-settings");
        fs::write(&kept_settings, "mine").map_err(to_case_error)?;
        let named_folder = home.join(agent.own_folder);
        let own_folder = if is_folder_linked {
            symlink(&kept_folder, &named_folder).map_err(to_case_error)?;
            kept_folder
        } else {
            fs::create_dir(&named_folder).map_err(to_case_error)?;
            named_folder
        };
        let settings = own_folder.join(agent.settings);
        symlink(&kept_settings, &settings).map_err(to_case_error)?;

        let guarded = guard_agent(&folders, agent, BTreeMap::new())?;

        check_settings_stay(&guarded, &own_folder, &settings)?;
        prop_assert!(!guarded.can_change(&kept_settings));
    }

    #[test]
    fn test_allow_subscription_files_property_settings_cannot_be_moved_away(
        agent in select(AGENTS.to_vec()),
        inside in "[a-z]{1,8}-own",
    ) {
        let folders = prepare_folders("home", 0).map_err(to_case_error)?;
        let number = ExtraSubscriptionNumber::try_from(SUBSCRIPTION_NUMBER)
            .map_err(to_case_error)?;
        let subscription = ExtraSubscription {
            agent: agent.kind,
            number,
        };
        let runner_data = &folders.guard.private_folders[0];
        let own_folder = locate_subscription_folder(runner_data, subscription);
        let environment =
            build_subscription_environment(agent.kind, &own_folder);

        let guarded = guard_agent(&folders, agent, environment)?;

        let settings = own_folder.join(agent.subscription_settings);
        check_settings_stay(&guarded, &own_folder, &settings)?;
        prop_assert!(guarded.can_change(&own_folder.join(&inside)));
        prop_assert!(guarded.can_move(&own_folder.join(&inside)));
    }

    #[test]
    fn test_guard_local_process_property_the_task_folder_cannot_be_moved_away(
        inside in "[a-z]{1,8}",
    ) {
        let folders = prepare_folders("home", 0).map_err(to_case_error)?;
        let program = folders.program.display().to_string();

        let guarded = folders.guard_program(&program)?;

        let task_folder = &folders.mounts.task_folder;
        prop_assert!(!guarded.can_move(task_folder));
        prop_assert!(guarded.can_change(task_folder));
        prop_assert!(guarded.can_move(&task_folder.join(&inside)));
    }

    #[test]
    fn test_guard_local_process_property_git_folders_cannot_be_moved_away(
        git_directory_count in 1_usize..4,
        inside in "[a-z]{1,8}",
    ) {
        let folders = prepare_folders("home", git_directory_count)
            .map_err(to_case_error)?;
        let program = folders.program.display().to_string();

        let guarded = folders.guard_program(&program)?;

        for git_directory in &folders.mounts.git_directories {
            for name in ["hooks", "config"] {
                let settings = git_directory.join(name);
                check_settings_stay(&guarded, git_directory, &settings)?;
            }
            let objects = git_directory.join("objects").join(&inside);
            prop_assert!(guarded.can_move(&objects));
        }
    }
}
