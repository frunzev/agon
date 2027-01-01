use std::collections::BTreeMap;
use std::time::Duration;

use agon_modules::agents::{
    AgentSandbox, SandboxKind, SandboxSettings, build_runner_configuration,
};
use agon_modules::tasks::RunnerSettings;
use proptest::prelude::*;

use crate::support::property_failure::fail;
use crate::support::runner_bridge_properties::runner_settings_samples::{
    container_strategy, data_directory, settings_strategy,
};

const CLAIM_INTERVAL: Duration = Duration::from_secs(1);

fn build_sandboxes(
    settings: &RunnerSettings,
    offered: &[SandboxSettings],
) -> Result<Vec<AgentSandbox>, TestCaseError> {
    let configuration = build_runner_configuration(
        settings,
        offered,
        &data_directory(),
        CLAIM_INTERVAL,
        &BTreeMap::new(),
    )
    .map_err(fail)?;
    Ok(configuration.sandboxes)
}

proptest! {
    #[test]
    fn test_unused_container_property_this_computer_carries_no_image(
        settings in settings_strategy(),
        container in container_strategy(),
    ) {
        let offered = [SandboxSettings::LocalProcess, container];

        let sandboxes = build_sandboxes(&settings, &offered)?;

        prop_assert_eq!(sandboxes[0].kind, SandboxKind::LocalProcess);
        prop_assert!(sandboxes[0].engine.image.is_empty());
    }

    #[test]
    fn test_unused_container_property_ignores_the_given_container(
        settings in settings_strategy(),
        container in container_strategy(),
    ) {
        let mut local_settings = settings.clone();
        local_settings.sandbox = SandboxSettings::LocalProcess;
        let mut container_settings = settings;
        container_settings.sandbox = container;
        let offered = [SandboxSettings::LocalProcess];

        let from_local = build_sandboxes(&local_settings, &offered)?;
        let from_container = build_sandboxes(&container_settings, &offered)?;

        prop_assert_eq!(from_local, from_container);
    }

    #[test]
    fn test_unused_container_property_every_local_sandbox_is_the_same(
        settings in settings_strategy(),
        container in container_strategy(),
    ) {
        let offered = [
            SandboxSettings::LocalProcess,
            container,
            SandboxSettings::LocalProcess,
        ];

        let sandboxes = build_sandboxes(&settings, &offered)?;

        prop_assert_eq!(&sandboxes[0], &sandboxes[2]);
    }

    #[test]
    fn test_describe_sandbox_property_the_sandbox_gets_its_own_folder(
        settings in settings_strategy(),
        image in "[a-z]{1,8}:[a-z0-9]{1,4}",
    ) {
        let offered = [SandboxSettings::Container {
            image: image.clone(),
            allowed_hosts: Vec::new(),
        }];

        let sandboxes = build_sandboxes(&settings, &offered)?;

        let engine = &sandboxes[0].engine;
        prop_assert_eq!(&engine.image, &image);
        prop_assert!(engine.folder.is_absolute());
        prop_assert_eq!(engine.login, None);
        prop_assert_eq!(sandboxes[0].machine.as_ref(), None);
    }
}
