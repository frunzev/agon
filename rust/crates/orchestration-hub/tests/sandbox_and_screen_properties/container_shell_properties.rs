use orchestration_hub::container_network::ContainerNetwork;
use orchestration_hub::container_shells::{
    describe_container_search, describe_container_shell,
};
use proptest::prelude::*;

use crate::sandbox_support::{
    any_inner_command, any_mounts, any_settings, wrap_in_container,
};

const LABEL_OPTION: &str = "--label";
const FILTER_PREFIX: &str = "label=";

proptest! {
    #[test]
    fn test_describe_container_search_property_finds_the_started_container(
        (settings, program) in any_settings(),
        command in any_inner_command(),
        mounts in any_mounts(),
    ) {
        let started = wrap_in_container(
            &settings,
            &command,
            &mounts,
            &ContainerNetwork::Closed,
        )
        .map_err(|problem| TestCaseError::fail(problem.to_string()))?;
        let search =
            describe_container_search(settings.engine, &mounts.task_folder);

        let label_position = started
            .arguments
            .iter()
            .position(|argument| argument == LABEL_OPTION)
            .ok_or_else(|| TestCaseError::fail("no label"))?;
        let label = &started.arguments[label_position + 1];
        let filter = search.arguments.last().cloned().unwrap_or_default();
        prop_assert_eq!(search.program, program);
        prop_assert_eq!(filter, format!("{FILTER_PREFIX}{label}"));
    }

    #[test]
    fn test_describe_container_shell_property_enters_the_named_container(
        (settings, program) in any_settings(),
        container_id in "[0-9a-f]{12}",
    ) {
        let shell = describe_container_shell(settings.engine, &container_id);

        let ending = &shell.arguments[shell.arguments.len() - 2..];
        prop_assert_eq!(shell.program, program);
        prop_assert_eq!(&shell.arguments[0], "exec");
        prop_assert_eq!(&ending[0], &container_id);
        prop_assert!(shell.arguments.contains(&"--tty".to_owned()));
    }
}
