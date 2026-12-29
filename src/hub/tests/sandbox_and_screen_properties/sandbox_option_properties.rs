use orchestration_core::device::SandboxKind;
use orchestration_hub::container_network::ContainerNetwork;
use orchestration_hub::sandbox::{
    ContainerEngine, ContainerSettings, SandboxError,
    wrap_in_sandbox_keeping_input_open,
};
use proptest::prelude::*;
use proptest::sample::select;

use crate::container_cases::{any_container_case, wrap_case_or_fail};
use crate::sandbox_and_screen_properties::hostile_mounts::container_options;
use crate::sandbox_and_screen_properties::sandbox_mount_properties::agent_command;
use crate::sandbox_support::{
    any_inner_command, any_mounts, any_network, any_settings,
    wrap_in_container,
};

const WHITE_SPACE: [char; 6] =
    [' ', '\t', '\n', '\u{a0}', '\u{3000}', '\u{2028}'];

proptest! {
    #[test]
    fn test_engine_program_property_each_engine_runs_its_own_program(
        case in any_container_case(),
    ) {
        let wrapped = wrap_case_or_fail(&case, &ContainerNetwork::Closed)?;

        prop_assert_eq!(wrapped.program, case.program);
    }

    #[test]
    fn test_engine_program_property_engine_never_changes_the_arguments(
        image in "[a-z0-9][a-z0-9./:_-]{0,29}",
        command in any_inner_command(),
        mounts in any_mounts(),
        network in any_network(),
    ) {
        let docker = ContainerSettings {
            engine: ContainerEngine::Docker,
            image: image.clone(),
        };
        let podman = ContainerSettings {
            engine: ContainerEngine::Podman,
            image,
        };

        let by_docker =
            wrap_in_container(&docker, &command, &mounts, &network);
        let by_podman =
            wrap_in_container(&podman, &command, &mounts, &network);

        let docker_arguments = by_docker.map(|wrapped| wrapped.arguments);
        let podman_arguments = by_podman.map(|wrapped| wrapped.arguments);
        prop_assert_eq!(docker_arguments, podman_arguments);
    }

    #[test]
    fn test_engine_program_property_open_input_uses_the_same_program(
        (settings, program) in any_settings(),
        command in any_inner_command(),
        mounts in any_mounts(),
    ) {
        let wrapped = wrap_in_sandbox_keeping_input_open(
            SandboxKind::Container,
            &settings,
            &command,
            &mounts,
            &ContainerNetwork::Closed,
        )
        .map_err(|problem| TestCaseError::fail(problem.to_string()))?;

        prop_assert_eq!(wrapped.program, program);
    }

    #[test]
    fn test_ensure_valid_image_property_any_white_space_is_refused(
        start in "[a-z]{1,5}",
        end in "[a-z]{0,5}",
        white_space in select(WHITE_SPACE.to_vec()),
        mounts in any_mounts(),
    ) {
        let image = format!("{start}{white_space}{end}");
        let settings = ContainerSettings {
            engine: ContainerEngine::Docker,
            image: image.clone(),
        };

        let wrapped = wrap_in_container(
            &settings,
            &agent_command(&[]),
            &mounts,
            &ContainerNetwork::Closed,
        );

        prop_assert_eq!(wrapped, Err(SandboxError::InvalidImage(image)));
    }

    #[test]
    fn test_ensure_valid_image_property_image_comes_right_after_options(
        case in any_container_case(),
    ) {
        let wrapped = wrap_case_or_fail(&case, &ContainerNetwork::Closed)?;

        let options = container_options(&wrapped, &case.command);
        let image_position = options.len();
        let image = &wrapped.arguments[image_position];
        prop_assert_eq!(image, &case.settings.image);
        prop_assert_eq!(
            &wrapped.arguments[image_position + 1],
            &case.command.program,
        );
    }

    #[test]
    fn test_ensure_valid_image_property_option_like_images_are_refused(
        option in "-{1,2}[a-z]{0,8}(=[a-z/]{0,6})?",
        mounts in any_mounts(),
    ) {
        let settings = ContainerSettings {
            engine: ContainerEngine::Podman,
            image: option.clone(),
        };

        let wrapped = wrap_in_container(
            &settings,
            &agent_command(&[]),
            &mounts,
            &ContainerNetwork::Closed,
        );

        prop_assert_eq!(wrapped, Err(SandboxError::InvalidImage(option)));
    }
}
