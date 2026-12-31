use agon_modules::agents::{
    ContainerNetwork, LOCKED_DOWN, MountedThing, SandboxError, SandboxKind,
    WorkspaceMounts, list_network_options, list_start_words, wrap_in_sandbox,
};
use agon_shared::processes::CommandSpecification;
use proptest::prelude::*;

use crate::run_agent::device::container_cases::{
    any_container_case, wrap_case_or_fail,
};
use crate::run_agent::device::sandbox_and_screen_properties::hostile_mounts::{
    container_options, mount_values,
};
use crate::run_agent::device::sandbox_support::{
    any_inner_command, any_mounts, any_network, any_settings,
};

const CONTAINER_OPTION_FLAGS: [&str; 12] = [
    "--rm",
    "--pull",
    "--log-driver",
    "--cap-drop",
    "--security-opt",
    "--pids-limit",
    "--label",
    "--mount",
    "--workdir",
    "--env",
    "--network",
    "--dns",
];
const TASK_FOLDER_LABEL: &str = "agents-orchestration.task-folder";
const HIDDEN_HARDWARE: [&str; 6] =
    ["block", "bus", "class", "dev", "devices", "module"];
const HOMES: [&str; 2] = [
    "CLAUDE_CONFIG_DIR=/agon/home/claude",
    "CODEX_HOME=/agon/home/codex",
];

fn expected_mount_values(mounts: &WorkspaceMounts) -> Vec<String> {
    let mut values = vec![format!(
        "type=bind,source={},target=/workspace",
        mounts.task_folder.display(),
    )];
    for mount in &mounts.container_mounts {
        let target = &mount.seen_as;
        values.push(match &mount.thing {
            MountedThing::Memory => format!("type=tmpfs,target={target}"),
            MountedThing::Changeable(source) => {
                format!(
                    "type=bind,source={},target={target}",
                    source.display()
                )
            }
            MountedThing::ReadOnly(source) => {
                let source = source.display();
                format!("type=bind,source={source},target={target},readonly")
            }
        });
    }
    for hidden in HIDDEN_HARDWARE {
        values.push(format!("type=tmpfs,target=/sys/{hidden}"));
    }
    values
}

fn expected_home_options(network: &ContainerNetwork) -> Vec<String> {
    let ContainerNetwork::Gated { name, .. } = network else {
        return Vec::new();
    };
    let mut options = vec![
        "--mount".to_owned(),
        format!("type=volume,source={name},target=/agon/home"),
    ];
    for home in HOMES {
        options.push("--env".to_owned());
        options.push(home.to_owned());
    }
    options
}

fn expected_container_arguments(
    image: &str,
    command: &CommandSpecification,
    mounts: &WorkspaceMounts,
    network: &ContainerNetwork,
) -> Vec<String> {
    let label =
        format!("{TASK_FOLDER_LABEL}={}", mounts.task_folder.display());
    let mut arguments = vec!["run".to_string(), "--rm".to_string()];
    arguments.extend(LOCKED_DOWN.map(str::to_owned));
    arguments.extend(["--label".to_string(), label]);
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
    arguments.extend(expected_home_options(network));
    arguments.push(image.to_string());
    if network != &ContainerNetwork::Closed {
        arguments.extend(list_start_words());
    }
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

        let options = container_options(&wrapped, &case.command);
        let mut expected = expected_mount_values(&case.mounts);
        expected.extend(mount_values(&expected_home_options(&network)));
        let flags: Vec<&String> = options
            .iter()
            .filter(|option| option.starts_with('-'))
            .collect();
        prop_assert_eq!(&options[0], "run");
        prop_assert_eq!(mount_values(options), expected);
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
