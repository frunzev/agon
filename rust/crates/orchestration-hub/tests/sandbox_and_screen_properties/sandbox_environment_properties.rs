use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::path::PathBuf;

use orchestration_core::device::SandboxKind;
use orchestration_hub::command_specification::CommandSpecification;
use orchestration_hub::container_network::ContainerNetwork;
use orchestration_hub::proxy_variables::describe_proxy_variables;
use orchestration_hub::sandbox::{
    SandboxError, wrap_in_sandbox, wrap_in_sandbox_keeping_input_open,
};
use orchestration_hub::workspace_mounts::WorkspaceMounts;
use proptest::collection::btree_map;
use proptest::prelude::*;
use proptest::sample::select;

use crate::sandbox_and_screen_properties::container_environment::{
    command_with, run_in_task_folder, wrap_with_secrets,
};
use crate::sandbox_and_screen_properties::hostile_mounts::container_options;
use crate::sandbox_support::{
    any_inner_command, any_mounts, any_network, any_settings,
    wrap_in_container,
};

const CLOSED_NETWORK: &ContainerNetwork = &ContainerNetwork::Closed;
const ENVIRONMENT_OPTION: &str = "--env";
const KEEP_INPUT_OPEN_OPTION: &str = "--interactive";
const SECRET_PATTERN: &str = "secret-[a-z0-9]{8,16}";
const NAME_PATTERN: &str = "[A-Za-z_][A-Za-z0-9_]{0,10}";
const ANY_NAME_PATTERN: &str = "[A-Za-z0-9_=$ .\\-éÉ名]{0,8}";
const UNSAFE_FOLDERS: [&str; 4] = ["", "relative/folder", "/", "/a/../b"];
const SANDBOX_KINDS: [SandboxKind; 3] = [
    SandboxKind::LocalProcess,
    SandboxKind::Container,
    SandboxKind::MicroVirtualMachine,
];

fn is_name_character(character: char) -> bool {
    character == '_' || character.is_ascii_alphanumeric()
}

fn is_posix_name(name: &str) -> bool {
    let mut characters = name.chars();
    let Some(first) = characters.next() else {
        return false;
    };
    let is_name_start = first == '_' || first.is_ascii_alphabetic();
    is_name_start && characters.all(is_name_character)
}

fn read_effective_environment(
    wrapped: &CommandSpecification,
    options: &[String],
) -> BTreeMap<String, String> {
    let mut effective = BTreeMap::new();
    for pair in options.windows(2) {
        if pair[0] != ENVIRONMENT_OPTION {
            continue;
        }
        let assignment = match pair[1].split_once('=') {
            Some((name, value)) => Some((name.to_owned(), value.to_owned())),
            None => wrapped
                .environment
                .get(&pair[1])
                .map(|value| (pair[1].clone(), value.clone())),
        };
        if let Some((name, value)) = assignment {
            effective.insert(name, value);
        }
    }
    effective
}

proptest! {
    #[test]
    fn test_ensure_valid_environment_names_property_values_stay_hidden(
        (settings, _program) in any_settings(),
        mounts in any_mounts(),
        environment in btree_map(NAME_PATTERN, SECRET_PATTERN, 0..5),
    ) {
        let secrets = wrap_with_secrets(&settings, &mounts, &environment)?;

        let wrapped = secrets.wrapped;
        for secret in environment.values() {
            let is_shown = wrapped
                .arguments
                .iter()
                .any(|argument| argument.contains(secret.as_str()));
            prop_assert!(!is_shown, "{secret}");
        }
        prop_assert_eq!(wrapped.environment, environment);
    }

    #[test]
    fn test_list_network_options_property_the_gate_cannot_be_replaced(
        (settings, _program) in any_settings(),
        mounts in any_mounts(),
        gate in any::<([u8; 4], u16)>().prop_map(SocketAddr::from),
        other_proxy in "http://[a-z.]{1,20}",
    ) {
        let gate_variables = describe_proxy_variables(gate);
        let mut environment = BTreeMap::new();
        for name in gate_variables.keys() {
            environment.insert(name.clone(), other_proxy.clone());
        }
        let command = command_with(environment);
        let name = "run-network".to_owned();
        let network = ContainerNetwork::Gated { name, gate };

        let wrapped = wrap_in_container(&settings, &command, &mounts, &network)
            .map_err(|problem| TestCaseError::fail(problem.to_string()))?;

        let options = container_options(&wrapped, &command);
        let effective = read_effective_environment(&wrapped, options);
        for (name, proxy) in gate_variables {
            prop_assert_eq!(effective.get(&name), Some(&proxy));
        }
    }

    #[test]
    fn test_ensure_valid_environment_names_property_each_name_passes_once(
        (settings, _program) in any_settings(),
        mounts in any_mounts(),
        environment in btree_map(NAME_PATTERN, SECRET_PATTERN, 0..5),
    ) {
        let secrets = wrap_with_secrets(&settings, &mounts, &environment)?;

        let options = container_options(&secrets.wrapped, &secrets.command);
        let effective = read_effective_environment(&secrets.wrapped, options);
        prop_assert_eq!(effective, environment);
    }

    #[test]
    fn test_is_valid_environment_name_property_matches_the_posix_rule(
        (settings, _program) in any_settings(),
        mounts in any_mounts(),
        name in ANY_NAME_PATTERN,
    ) {
        let environment = BTreeMap::from([(name.clone(), "value".to_owned())]);
        let command = command_with(environment);

        let wrapped =
            wrap_in_container(&settings, &command, &mounts, CLOSED_NETWORK);

        let expected_error =
            SandboxError::InvalidEnvironmentName(name.clone());
        let is_accepted = wrapped.is_ok();
        prop_assert_eq!(is_accepted, is_posix_name(&name));
        if !is_accepted {
            prop_assert_eq!(wrapped, Err(expected_error));
        }
    }

    #[test]
    fn test_is_valid_environment_name_property_assignments_are_refused(
        (settings, _program) in any_settings(),
        mounts in any_mounts(),
        name in "[A-Z_]{1,6}",
        value in "[a-z0-9]{0,6}",
    ) {
        let assignment = format!("{name}={value}");
        let environment =
            BTreeMap::from([(assignment.clone(), "value".to_owned())]);
        let command = command_with(environment);

        let wrapped =
            wrap_in_container(&settings, &command, &mounts, CLOSED_NETWORK);

        let expected = SandboxError::InvalidEnvironmentName(assignment);
        prop_assert_eq!(wrapped, Err(expected));
    }

    #[test]
    fn test_is_valid_environment_name_property_mixed_case_names_pass(
        (settings, _program) in any_settings(),
        mounts in any_mounts(),
        name in "_?[a-z][A-Za-z0-9_]{0,10}",
    ) {
        let environment = BTreeMap::from([(name, "value".to_owned())]);
        let command = command_with(environment);

        let wrapped =
            wrap_in_container(&settings, &command, &mounts, CLOSED_NETWORK);

        prop_assert!(wrapped.is_ok());
    }

    #[test]
    fn test_wrap_with_input_options_property_unsafe_folders_fail_first(
        kind in select(SANDBOX_KINDS.to_vec()),
        (settings, _program) in any_settings(),
        command in any_inner_command(),
        folder in select(UNSAFE_FOLDERS.to_vec()),
    ) {
        let task_folder = PathBuf::from(folder);
        let mounts = WorkspaceMounts {
            project_folders: Vec::new(),
            task_folder: task_folder.clone(),
            git_directories: Vec::new(),
            placeholder_mounts: Vec::new(),
        };

        let closed = wrap_in_sandbox(
            kind,
            &settings,
            &command,
            &mounts,
            CLOSED_NETWORK,
        );
        let kept_open = wrap_in_sandbox_keeping_input_open(
            kind,
            &settings,
            &command,
            &mounts,
            CLOSED_NETWORK,
        );

        let expected = SandboxError::UnsafeWorkspaceDirectory(task_folder);
        prop_assert_eq!(closed, Err(expected.clone()));
        prop_assert_eq!(kept_open, Err(expected));
    }

    #[test]
    fn test_wrap_with_input_options_property_micro_machines_never_open_input(
        (settings, _program) in any_settings(),
        command in any_inner_command(),
        mounts in any_mounts(),
        network in any_network(),
    ) {
        let kept_open = wrap_in_sandbox_keeping_input_open(
            SandboxKind::MicroVirtualMachine,
            &settings,
            &command,
            &mounts,
            &network,
        );

        let expected = SandboxError::MicroVirtualMachineNotSupported;
        prop_assert_eq!(kept_open, Err(expected));
    }

    #[test]
    fn test_wrap_with_input_options_property_local_runs_replace_the_folder(
        (settings, _program) in any_settings(),
        command in any_inner_command(),
        mounts in any_mounts(),
        earlier_folder in "/[a-z]{1,8}",
    ) {
        let command = CommandSpecification {
            working_directory: Some(PathBuf::from(earlier_folder)),
            ..command
        };

        let wrapped = wrap_in_sandbox_keeping_input_open(
            SandboxKind::LocalProcess,
            &settings,
            &command,
            &mounts,
            CLOSED_NETWORK,
        );

        prop_assert_eq!(wrapped, Ok(run_in_task_folder(command, &mounts)));
    }

    #[test]
    fn test_wrap_in_sandbox_keeping_input_open_property_one_flag_before_image(
        (settings, _program) in any_settings(),
        command in any_inner_command(),
        mounts in any_mounts(),
        network in any_network(),
    ) {
        let kept_open = wrap_in_sandbox_keeping_input_open(
            SandboxKind::Container,
            &settings,
            &command,
            &mounts,
            &network,
        )
        .map_err(|problem| TestCaseError::fail(problem.to_string()))?;

        let options = container_options(&kept_open, &command);
        let flag_count = options
            .iter()
            .filter(|option| *option == KEEP_INPUT_OPEN_OPTION)
            .count();
        prop_assert_eq!(flag_count, 1);
        let last_option = options.last().map(String::as_str);
        prop_assert_eq!(last_option, Some(KEEP_INPUT_OPEN_OPTION));
    }
}
