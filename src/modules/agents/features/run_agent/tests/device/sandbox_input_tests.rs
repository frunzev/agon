use agon_modules::agents::{
    LOCKED_DOWN, SandboxKind, wrap_in_sandbox,
    wrap_in_sandbox_keeping_input_open,
};
use proptest::prelude::*;

use crate::run_agent::device::sandbox_and_screen_properties::hostile_mounts::container_options;
use crate::run_agent::device::sandbox_support::{
    any_inner_command, any_mounts, any_network, any_settings,
    wrap_in_container,
};

const KEEP_INPUT_OPEN_OPTION: &str = "--interactive";

proptest! {
    #[test]
    fn test_wrap_in_sandbox_keeping_input_open_property_container_listens(
        (settings, _program) in any_settings(),
        command in any_inner_command(),
        mounts in any_mounts(),
        network in any_network(),
    ) {
        let closed = wrap_in_container(&settings, &command, &mounts, &network)
            .map_err(|problem| TestCaseError::fail(problem.to_string()))?;
        let kept_open = wrap_in_sandbox_keeping_input_open(
            SandboxKind::Container,
            &settings,
            &command,
            &mounts,
            &network,
        );

        let mut kept_open = kept_open
            .map_err(|problem| TestCaseError::fail(problem.to_string()))?;
        let options = container_options(&kept_open, &command);
        let position = options
            .iter()
            .position(|option| option == KEEP_INPUT_OPEN_OPTION);
        prop_assert!(position > Some(LOCKED_DOWN.len()));
        if let Some(position) = position {
            kept_open.arguments.remove(position);
        }
        prop_assert_eq!(kept_open, closed);
    }

    #[test]
    fn test_wrap_in_sandbox_keeping_input_open_property_local_is_unchanged(
        (settings, _program) in any_settings(),
        command in any_inner_command(),
        mounts in any_mounts(),
        network in any_network(),
    ) {
        let kind = SandboxKind::LocalProcess;
        let closed =
            wrap_in_sandbox(kind, &settings, &command, &mounts, &network);

        let kept_open = wrap_in_sandbox_keeping_input_open(
            kind,
            &settings,
            &command,
            &mounts,
            &network,
        );

        prop_assert_eq!(kept_open, closed);
    }

    #[test]
    fn test_wrap_in_sandbox_property_closed_input_never_listens(
        (settings, _program) in any_settings(),
        command in any_inner_command(),
        mounts in any_mounts(),
        network in any_network(),
    ) {
        let option = KEEP_INPUT_OPEN_OPTION.to_string();
        prop_assume!(!command.arguments.contains(&option));

        let closed = wrap_in_container(&settings, &command, &mounts, &network)
            .map_err(|problem| TestCaseError::fail(problem.to_string()))?;

        let listens = closed
            .arguments
            .iter()
            .any(|argument| argument == KEEP_INPUT_OPEN_OPTION);
        prop_assert!(!listens);
    }
}
