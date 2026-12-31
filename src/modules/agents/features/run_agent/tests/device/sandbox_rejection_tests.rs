use std::collections::BTreeMap;
use std::path::PathBuf;

use agon_modules::agents::{
    ContainerMount, ContainerSettings, MountedThing, SandboxError,
    SandboxKind, WorkspaceMounts, wrap_in_sandbox,
};
use agon_shared::processes::CommandSpecification;
use proptest::prelude::*;
use proptest::sample::select;

use crate::run_agent::device::sandbox_support::{
    any_engine, any_inner_command, any_mounts, any_network, any_settings,
    wrap_in_container,
};

fn any_unsafe_folder() -> impl Strategy<Value = PathBuf> {
    prop_oneof![
        Just(PathBuf::from("/")),
        Just(PathBuf::from("")),
        "[a-z]{1,8}(/[a-z]{1,8}){0,2}".prop_map(PathBuf::from),
        "/[a-z]{1,8}/\\.\\.(/[a-z]{1,8}){0,2}".prop_map(PathBuf::from),
    ]
}

fn any_unsafe_git_directory() -> impl Strategy<Value = PathBuf> {
    prop_oneof![
        any_unsafe_folder(),
        "[a-z]{1,8}/\\.git".prop_map(PathBuf::from),
        "/[a-z]{1,8}/\\.\\./\\.git".prop_map(PathBuf::from),
        "/[a-z]{1,5}[,\"][a-z]{0,5}/\\.git".prop_map(PathBuf::from),
    ]
}

proptest! {
    #[test]
    fn test_wrap_in_sandbox_property_unsafe_task_folder_is_rejected(
        kind in prop_oneof![
            Just(SandboxKind::Container),
            Just(SandboxKind::LocalProcess),
        ],
        (settings, _program) in any_settings(),
        command in any_inner_command(),
        mounts in any_mounts(),
        network in any_network(),
        task_folder in any_unsafe_folder(),
    ) {
        let mounts = WorkspaceMounts {
            task_folder: task_folder.clone(),
            ..mounts
        };

        let wrapped =
            wrap_in_sandbox(kind, &settings, &command, &mounts, &network);

        let expected = SandboxError::UnsafeWorkspaceDirectory(task_folder);
        prop_assert_eq!(wrapped, Err(expected));
    }

    #[test]
    fn test_wrap_in_sandbox_property_mount_breaking_task_folder_is_rejected(
        (settings, _program) in any_settings(),
        command in any_inner_command(),
        mounts in any_mounts(),
        network in any_network(),
        task_folder in "/[a-z]{1,5}[,\"][a-z]{0,5}".prop_map(PathBuf::from),
    ) {
        let mounts = WorkspaceMounts {
            task_folder: task_folder.clone(),
            ..mounts
        };

        let wrapped =
            wrap_in_container(&settings, &command, &mounts, &network);

        let expected = SandboxError::UnsafeWorkspaceDirectory(task_folder);
        prop_assert_eq!(wrapped, Err(expected));
    }

    #[test]
    fn test_wrap_in_sandbox_property_unsafe_git_directory_is_rejected(
        (settings, _program) in any_settings(),
        command in any_inner_command(),
        mounts in any_mounts(),
        network in any_network(),
        git_directory in any_unsafe_git_directory(),
        show in select([MountedThing::Changeable, MountedThing::ReadOnly]),
    ) {
        let mut mounts = mounts;
        mounts.container_mounts.push(ContainerMount {
            thing: show(git_directory.clone()),
            seen_as: "/agon/repositories/0/.git".to_owned(),
        });

        let wrapped =
            wrap_in_container(&settings, &command, &mounts, &network);

        let expected = SandboxError::UnsafeGitDirectory(git_directory);
        prop_assert_eq!(wrapped, Err(expected));
    }

    #[test]
    fn test_wrap_in_sandbox_property_invalid_image_is_rejected(
        engine in any_engine(),
        command in any_inner_command(),
        mounts in any_mounts(),
        network in any_network(),
        image in prop_oneof![
            Just(String::new()),
            "-[a-z]{0,8}",
            "[a-z]{1,4} [a-z]{1,4}",
        ],
    ) {
        let settings = ContainerSettings {
            engine: engine.0,
            image,
            login: None,
        };

        let wrapped =
            wrap_in_container(&settings, &command, &mounts, &network);

        let expected = Err(SandboxError::InvalidImage(settings.image));
        prop_assert_eq!(wrapped, expected);
    }

    #[test]
    fn test_wrap_in_sandbox_property_invalid_environment_name_is_rejected(
        (settings, _program) in any_settings(),
        mounts in any_mounts(),
        network in any_network(),
        name in prop_oneof![
            Just(String::new()),
            "[0-9][A-Z]{0,4}",
            "[A-Z]{1,4}[=\\- ][A-Z]{0,4}",
        ],
    ) {
        let environment =
            BTreeMap::from([(name.clone(), "value".to_string())]);
        let command = CommandSpecification {
            program: "claude".to_string(),
            arguments: Vec::new(),
            environment,
            working_directory: None,
        };

        let wrapped =
            wrap_in_container(&settings, &command, &mounts, &network);

        let expected = SandboxError::InvalidEnvironmentName(name);
        prop_assert_eq!(wrapped, Err(expected));
    }
}
