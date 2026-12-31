use std::collections::BTreeMap;

use agon_modules::agents::{
    ContainerEngine, ContainerNetwork, ContainerSettings, SandboxError,
    list_start_words,
};
use agon_shared::processes::CommandSpecification;
use proptest::prelude::*;

use crate::run_agent::device::sandbox_and_screen_properties::hostile_mounts::{
    DockerMount, HostileMounts, REPOSITORIES, WORKSPACE, any_hostile_name,
    any_mounts_named_by, any_safe_name, bind_mounts, container_options,
    intended_mounts, mount_values, read_mount_like_docker,
};
use crate::run_agent::device::sandbox_support::{
    any_engine, any_inner_command, any_network, any_settings,
    wrap_in_container,
};

const AGENT_PROGRAM: &str = "claude";
const AGENT_IMAGE: &str = "agent-image";
const HIDDEN_HARDWARE: [&str; 6] = [
    "type=tmpfs,target=/sys/block",
    "type=tmpfs,target=/sys/bus",
    "type=tmpfs,target=/sys/class",
    "type=tmpfs,target=/sys/dev",
    "type=tmpfs,target=/sys/devices",
    "type=tmpfs,target=/sys/module",
];
const EQUALS_NAME_PATTERN: &str = "[a-z]{0,3}=[a-z=]{0,3}";

pub fn agent_command(arguments: &[&str]) -> CommandSpecification {
    CommandSpecification {
        program: AGENT_PROGRAM.to_owned(),
        arguments: arguments.iter().map(ToString::to_string).collect(),
        environment: BTreeMap::new(),
        working_directory: None,
    }
}

pub fn agent_settings(engine: ContainerEngine) -> ContainerSettings {
    ContainerSettings {
        engine,
        image: AGENT_IMAGE.to_owned(),
        login: None,
    }
}

pub fn read_wrapped_mounts(
    hostile: &HostileMounts,
) -> Result<Vec<Option<DockerMount>>, SandboxError> {
    let command = agent_command(&["--mount"]);
    let settings = agent_settings(ContainerEngine::Docker);
    let wrapped = wrap_in_container(
        &settings,
        &command,
        &hostile.mounts,
        &ContainerNetwork::Closed,
    )?;
    let mut docker_mounts = Vec::new();
    for value in bind_mounts(container_options(&wrapped, &command)) {
        docker_mounts.push(read_mount_like_docker(&value));
    }
    Ok(docker_mounts)
}

fn read_or_fail(
    hostile: &HostileMounts,
) -> Result<Vec<Option<DockerMount>>, TestCaseError> {
    read_wrapped_mounts(hostile)
        .map_err(|problem| TestCaseError::fail(problem.to_string()))
}

fn intended(hostile: &HostileMounts) -> Vec<Option<DockerMount>> {
    intended_mounts(hostile).into_iter().map(Some).collect()
}

proptest! {
    #[test]
    fn test_wrap_in_container_property_docker_reads_every_mount_as_intended(
        hostile in any_mounts_named_by(any_hostile_name()),
    ) {
        let Ok(docker_mounts) = read_wrapped_mounts(&hostile) else {
            return Ok(());
        };

        prop_assert_eq!(docker_mounts, intended(&hostile));
    }

    #[test]
    fn test_wrap_in_container_property_paths_without_breaking_characters_pass(
        hostile in any_mounts_named_by(any_safe_name()),
    ) {
        let docker_mounts = read_or_fail(&hostile)?;

        prop_assert_eq!(docker_mounts, intended(&hostile));
    }

    #[test]
    fn test_wrap_in_container_property_inner_command_follows_the_image(
        (settings, program) in any_settings(),
        command in any_inner_command(),
        hostile in any_mounts_named_by(any_safe_name()),
        network in any_network(),
    ) {
        let wrapped =
            wrap_in_container(&settings, &command, &hostile.mounts, &network)
                .map_err(|problem| TestCaseError::fail(problem.to_string()))?;

        let options = container_options(&wrapped, &command);
        let mut expected = vec![settings.image];
        if network != ContainerNetwork::Closed {
            expected.extend(list_start_words());
        }
        expected.push(command.program);
        expected.extend(command.arguments);
        prop_assert_eq!(&wrapped.program, program);
        prop_assert_eq!(&wrapped.arguments[options.len()..], expected);
        prop_assert_eq!(wrapped.working_directory, None);
    }

    #[test]
    fn test_describe_mounts_property_task_folder_is_mounted_first(
        hostile in any_mounts_named_by(any_safe_name()),
    ) {
        let docker_mounts = read_or_fail(&hostile)?;

        let expected = DockerMount {
            source: hostile.mounts.task_folder.display().to_string(),
            target: WORKSPACE.to_owned(),
            is_read_only: false,
        };
        prop_assert_eq!(&docker_mounts[0], &Some(expected));
    }

    #[test]
    fn test_describe_mounts_property_no_place_names_a_folder_of_the_computer(
        hostile in any_mounts_named_by(any_safe_name()),
    ) {
        let docker_mounts = read_or_fail(&hostile)?;

        for docker_mount in docker_mounts.iter().flatten() {
            let target = &docker_mount.target;
            let is_neutral = target.starts_with(WORKSPACE)
                || target.starts_with(REPOSITORIES);
            prop_assert!(is_neutral, "{target}");
        }
    }

    #[test]
    fn test_describe_mounts_property_bare_git_folders_are_never_mounted(
        hostile in any_mounts_named_by(any_safe_name()),
    ) {
        let mut undisguised = hostile.clone();
        undisguised.mounts.container_mounts.clear();
        undisguised.mounts.placeholder_mounts.clear();

        let docker_mounts = read_or_fail(&undisguised)?;

        prop_assert_eq!(docker_mounts.len(), 1);
    }

    #[test]
    fn test_describe_mounts_property_git_settings_and_covers_are_read_only(
        hostile in any_mounts_named_by(any_safe_name()),
    ) {
        let docker_mounts = read_or_fail(&hostile)?;

        let mut writable_count = 0;
        for docker_mount in docker_mounts.iter().flatten() {
            writable_count += usize::from(!docker_mount.is_read_only);
        }
        prop_assert_eq!(
            writable_count,
            1 + hostile.mounts.git_directories.len(),
        );
    }

    #[test]
    fn test_bind_mount_property_equals_signs_stay_inside_the_value(
        hostile in any_mounts_named_by(EQUALS_NAME_PATTERN.boxed()),
    ) {
        let docker_mounts = read_or_fail(&hostile)?;

        prop_assert_eq!(docker_mounts, intended(&hostile));
    }

    #[test]
    fn test_bind_mount_property_covered_targets_stay_inside_the_workspace(
        hostile in any_mounts_named_by(any_hostile_name()),
    ) {
        let Ok(docker_mounts) = read_wrapped_mounts(&hostile) else {
            return Ok(());
        };

        let workspace_child = format!("{WORKSPACE}/");
        let first_cover =
            docker_mounts.len() - hostile.mounts.placeholder_mounts.len();
        for docker_mount in docker_mounts[first_cover..].iter().flatten() {
            let target = &docker_mount.target;
            prop_assert!(target.starts_with(&workspace_child));
            prop_assert!(!target.contains("/../"));
        }
    }

    #[test]
    fn test_bind_mount_property_read_only_flag_is_the_last_field(
        (engine, _program) in any_engine(),
        hostile in any_mounts_named_by(any_safe_name()),
    ) {
        let command = agent_command(&[]);
        let settings = agent_settings(engine);
        let wrapped = wrap_in_container(
            &settings,
            &command,
            &hostile.mounts,
            &ContainerNetwork::Closed,
        )
        .map_err(|problem| TestCaseError::fail(problem.to_string()))?;

        let values = bind_mounts(container_options(&wrapped, &command));
        let intended = intended_mounts(&hostile);
        prop_assert_eq!(values.len(), intended.len());
        for (value, mount) in values.iter().zip(intended) {
            prop_assert_eq!(value.ends_with(",readonly"), mount.is_read_only);
            prop_assert!(value.starts_with("type=bind,source="));
        }
    }

    #[test]
    fn test_wrap_in_container_property_nothing_but_hardware_is_blanked(
        hostile in any_mounts_named_by(any_safe_name()),
    ) {
        let command = agent_command(&[]);
        let wrapped = wrap_in_container(
            &agent_settings(ContainerEngine::Docker),
            &command,
            &hostile.mounts,
            &ContainerNetwork::Closed,
        )
        .map_err(|problem| TestCaseError::fail(problem.to_string()))?;

        let options = container_options(&wrapped, &command);
        let mut blanked = mount_values(options);
        blanked.retain(|value| value.starts_with("type=tmpfs,"));
        prop_assert_eq!(blanked, HIDDEN_HARDWARE.to_vec());
    }
}
