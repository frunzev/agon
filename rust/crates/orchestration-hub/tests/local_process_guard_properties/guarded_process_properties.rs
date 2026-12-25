use std::env;

use orchestration_hub::command_specification::CommandSpecification;
use orchestration_hub::local_process_guard::{
    GuardProblem, LocalProcessGuard, guard_local_process,
};
use proptest::collection::{btree_map, vec};
use proptest::option;
use proptest::prelude::*;

use super::guarded_command::GuardedCommand;
use super::guarded_folders::{
    command_of, prepare_folders, to_case_error, write_program,
};

const GUARD_CASES: u32 = 32;
const NETWORK: &str = "network";
const SEARCH_PATH: &str = "PATH";

proptest! {
    #![proptest_config(ProptestConfig::with_cases(GUARD_CASES))]

    #[test]
    fn test_guard_local_process_property_the_inner_command_stays_whole(
        arguments in vec(any::<String>(), 0..5),
        environment in btree_map("[a-z]{1,8}", any::<String>(), 0..4),
        has_working_directory in any::<bool>(),
    ) {
        let folders = prepare_folders("home", 1).map_err(to_case_error)?;
        let program = folders.program.display().to_string();
        let working_directory =
            has_working_directory.then(|| folders.mounts.task_folder.clone());
        let command = CommandSpecification {
            environment: environment.clone(),
            working_directory: working_directory.clone(),
            ..command_of(&program, &arguments)
        };

        let guarded =
            guard_local_process(&command, &folders.mounts, &folders.guard)
                .map_err(to_case_error)?;

        prop_assert_eq!(&guarded.working_directory, &working_directory);
        for (name, value) in &environment {
            prop_assert_eq!(guarded.environment.get(name), Some(value));
        }
        let parsed = GuardedCommand::parse(&guarded)
            .ok_or_else(|| to_case_error("the profile is unreadable"))?;
        let mut expected_command = vec![program];
        expected_command.extend(arguments);
        prop_assert_eq!(parsed.inner_command, expected_command);
    }

    #[test]
    fn test_guard_local_process_property_only_the_proxy_is_reachable(
        proxy_port in 1_u16..,
        given_proxy in option::of("[a-z:/.]{1,20}"),
    ) {
        let folders = prepare_folders("home", 0).map_err(to_case_error)?;
        let guard = LocalProcessGuard {
            proxy_port,
            ..folders.guard.clone()
        };
        let program = folders.program.display().to_string();
        let mut command = command_of(&program, &[]);
        if let Some(given_proxy) = given_proxy {
            let name = "HTTPS_PROXY".to_owned();
            command.environment.insert(name, given_proxy);
        }

        let guarded = guard_local_process(&command, &folders.mounts, &guard)
            .map_err(to_case_error)?;

        let proxy_address = format!("http://127.0.0.1:{proxy_port}");
        prop_assert!(guarded.environment.contains_key("HTTPS_PROXY"));
        prop_assert!(guarded.environment.contains_key("http_proxy"));
        for address in guarded.environment.values() {
            prop_assert_eq!(address, &proxy_address);
        }
        let parsed = GuardedCommand::parse(&guarded)
            .ok_or_else(|| to_case_error("the profile is unreadable"))?;
        let network_rules: Vec<&String> = parsed
            .rules
            .iter()
            .filter(|rule| rule.contains(NETWORK))
            .collect();
        prop_assert_eq!(network_rules.len(), 2);
        prop_assert_eq!(network_rules[0], "(deny network*)");
        let local_target = format!("\"localhost:{proxy_port}\"");
        prop_assert!(network_rules[1].contains(&local_target));
    }

    #[test]
    fn test_guard_local_process_property_the_chosen_search_path_wins(
        name in "agent-[a-z]{1,8}",
        has_twin in any::<bool>(),
    ) {
        let folders = prepare_folders("home", 0).map_err(to_case_error)?;
        let chosen_folder = folders.root.join("chosen");
        let other_folder = folders.root.join("other");
        let chosen_program =
            write_program(&chosen_folder, &name).map_err(to_case_error)?;
        if has_twin {
            write_program(&other_folder, &name).map_err(to_case_error)?;
        }
        let search_path = env::join_paths([&chosen_folder, &other_folder])
            .map_err(to_case_error)?;
        let mut command = command_of(&name, &[]);
        command.environment.insert(
            SEARCH_PATH.to_owned(),
            search_path.to_string_lossy().into_owned(),
        );

        let guarded =
            guard_local_process(&command, &folders.mounts, &folders.guard)
                .map_err(to_case_error)?;

        let parsed = GuardedCommand::parse(&guarded)
            .ok_or_else(|| to_case_error("the profile is unreadable"))?;
        let expected_command = vec![chosen_program.display().to_string()];
        prop_assert_eq!(parsed.inner_command, expected_command);
    }

    #[test]
    fn test_guard_local_process_property_missing_programs_are_named(
        program in "[a-z]{12}-missing",
    ) {
        let folders = prepare_folders("home", 0).map_err(to_case_error)?;
        let command = command_of(&program, &[]);

        let guarded =
            guard_local_process(&command, &folders.mounts, &folders.guard);

        let Err(GuardProblem::ProgramMissing(missing)) = guarded else {
            return Err(TestCaseError::fail("the program must be missing"));
        };
        prop_assert_eq!(missing, program);
    }
}
