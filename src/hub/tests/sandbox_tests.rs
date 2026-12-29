#[path = "container_cases/mod.rs"]
mod container_cases;
mod sandbox_support;

use orchestration_core::device::SandboxKind;
use orchestration_hub::command_specification::CommandSpecification;
use orchestration_hub::container_network::{
    ContainerNetwork, list_network_options,
};
use orchestration_hub::sandbox::{SandboxError, wrap_in_sandbox};
use orchestration_hub::workspace_mounts::WorkspaceMounts;
use proptest::prelude::*;

use container_cases::{any_container_case, wrap_case_or_fail};
use sandbox_support::{
    any_inner_command, any_mounts, any_network, any_settings,
};

const CONTAINER_OPTION_FLAGS: [&str; 7] = [
    "--rm",
    "--label",
    "--mount",
    "--workdir",
    "--env",
    "--network",
    "--dns",
];
const TASK_FOLDER_LABEL: &str = "agents-orchestration.task-folder";
const GIT_SETTINGS: [&str; 2] = ["hooks", "config"];

fn expected_mount_values(mounts: &WorkspaceMounts) -> Vec<String> {
    let mut values = vec![format!(
        "type=bind,source={},target=/workspace",
        mounts.task_folder.display(),
    )];
    for git_directory in &mounts.git_directories {
        let shown = git_directory.display();
        values.push(format!("type=bind,source={shown},target={shown}"));
    }
    for git_directory in &mounts.git_directories {
        for settings_name in GIT_SETTINGS {
            let settings = git_directory.join(settings_name);
            let shown = settings.display();
            values.push(format!(
                "type=bind,source={shown},target={shown},readonly"
            ));
        }
    }
    values
}

fn expected_container_arguments(
    image: &str,
    command: &CommandSpecification,
    mounts: &WorkspaceMounts,
    network: &ContainerNetwork,
) -> Vec<String> {
    let label =
        format!("{TASK_FOLDER_LABEL}={}", mounts.task_folder.display());
    let mut arguments = vec![
        "run".to_string(),
        "--rm".to_string(),
        "--label".to_string(),
        label,
    ];
    for mount in expected_mount_values(mounts) {
        arguments.push("--mount".to_string());
        arguments.push(mount);
    }
    arguments.extend(["--workdir".to_string(), "/workspace".to_string()]);
    for name in command.environment.keys() {
        arguments.push("--env".to_string());
        arguments.push(name.clone());
    }
    arguments.extend(list_network_options(network));
    arguments.push(image.to_string());
    arguments.push(command.program.clone());
    arguments.extend(command.arguments.iter().cloned());
    arguments
}

proptest! {
    #[test]
    fn test_wrap_in_sandbox_property_container_arguments_are_exact(
        case in any_container_case(),
        network in any_network(),
    ) {
        let expected = CommandSpecification {
            program: case.program.to_string(),
            arguments: expected_container_arguments(
                &case.settings.image,
                &case.command,
                &case.mounts,
                &network,
            ),
            environment: case.command.environment.clone(),
            working_directory: None,
        };

        let wrapped = wrap_case_or_fail(&case, &network)?;

        prop_assert_eq!(wrapped, expected);
    }

    #[test]
    fn test_wrap_in_sandbox_property_mounts_only_task_folder_and_git(
        case in any_container_case(),
        network in any_network(),
    ) {
        let wrapped = wrap_case_or_fail(&case, &network)?;
        let command = &case.command;
        let mounts = &case.mounts;

        let options_length =
            wrapped.arguments.len() - command.arguments.len() - 2;
        let options = &wrapped.arguments[..options_length];
        let mut mount_values = Vec::new();
        for (position, option) in options.iter().enumerate() {
            if option == "--mount" {
                mount_values.push(options[position + 1].clone());
            }
        }
        let flags: Vec<&String> = options
            .iter()
            .filter(|option| option.starts_with('-'))
            .collect();
        prop_assert_eq!(&options[0], "run");
        prop_assert_eq!(mount_values, expected_mount_values(mounts));
        for flag in flags {
            prop_assert!(CONTAINER_OPTION_FLAGS.contains(&flag.as_str()));
        }
    }

    #[test]
    fn test_wrap_in_sandbox_property_local_process_runs_in_task_folder(
        (settings, _program) in any_settings(),
        command in any_inner_command(),
        mounts in any_mounts(),
        network in any_network(),
    ) {
        let expected = CommandSpecification {
            working_directory: Some(mounts.task_folder.clone()),
            ..command.clone()
        };

        let wrapped = wrap_in_sandbox(
            SandboxKind::LocalProcess,
            &settings,
            &command,
            &mounts,
            &network,
        );

        prop_assert_eq!(wrapped, Ok(expected));
    }

    #[test]
    fn test_wrap_in_sandbox_property_micro_virtual_machine_is_rejected(
        (settings, _program) in any_settings(),
        command in any_inner_command(),
        mounts in any_mounts(),
        network in any_network(),
    ) {
        let wrapped = wrap_in_sandbox(
            SandboxKind::MicroVirtualMachine,
            &settings,
            &command,
            &mounts,
            &network,
        );

        prop_assert_eq!(
            wrapped,
            Err(SandboxError::MicroVirtualMachineNotSupported),
        );
    }
}
