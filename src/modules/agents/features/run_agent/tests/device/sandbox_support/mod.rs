use std::net::SocketAddr;
use std::path::PathBuf;

use agon_modules::agents::{
    ContainerEngine, ContainerMount, ContainerNetwork, ContainerSettings,
    MountedThing, SandboxError, SandboxKind, WorkspaceMounts, wrap_in_sandbox,
};
use agon_shared::processes::CommandSpecification;
use proptest::prelude::*;

pub fn any_engine() -> impl Strategy<Value = (ContainerEngine, &'static str)> {
    prop_oneof![
        Just((ContainerEngine::Docker, "docker")),
        Just((ContainerEngine::Podman, "podman")),
    ]
}

pub fn any_settings()
-> impl Strategy<Value = (ContainerSettings, &'static str)> {
    let image = "[a-z0-9][a-z0-9./:_-]{0,29}";
    (any_engine(), image).prop_map(|((engine, program), image)| {
        (
            ContainerSettings {
                engine,
                image,
                login: None,
            },
            program,
        )
    })
}

pub fn any_folder() -> impl Strategy<Value = PathBuf> {
    "(/[a-z0-9_][a-z0-9_. -]{0,9}){1,4}".prop_map(PathBuf::from)
}

fn any_container_mount() -> impl Strategy<Value = ContainerMount> {
    let thing = prop_oneof![
        Just(MountedThing::Memory),
        any_folder().prop_map(MountedThing::Changeable),
        any_folder().prop_map(MountedThing::ReadOnly),
    ];
    let seen_as = "/agon/repositories/[0-9]/\\.git(/[a-z]{1,8})?";
    (thing, seen_as)
        .prop_map(|(thing, seen_as)| ContainerMount { thing, seen_as })
}

pub fn any_mounts() -> impl Strategy<Value = WorkspaceMounts> {
    let git_directory = any_folder().prop_map(|clone| clone.join(".git"));
    let git_directories = proptest::collection::vec(git_directory, 0..4);
    let container_mounts =
        proptest::collection::vec(any_container_mount(), 0..4);
    (any_folder(), git_directories, container_mounts).prop_map(
        |(task_folder, git_directories, container_mounts)| WorkspaceMounts {
            project_folders: Vec::new(),
            task_folder,
            git_directories,
            placeholder_mounts: Vec::new(),
            container_mounts,
        },
    )
}

pub fn any_network() -> impl Strategy<Value = ContainerNetwork> {
    let gate = any::<([u8; 4], u16)>().prop_map(SocketAddr::from);
    let gated = ("[a-z][a-z0-9-]{0,19}", gate)
        .prop_map(|(name, gate)| ContainerNetwork::Gated { name, gate });
    prop_oneof![Just(ContainerNetwork::Closed), gated]
}

pub fn any_inner_command() -> impl Strategy<Value = CommandSpecification> {
    let argument = prop_oneof![
        any::<String>(),
        Just("-v".to_string()),
        Just("--mount".to_string()),
        Just("--volume=/:/host".to_string()),
        Just("--privileged".to_string()),
    ];
    let arguments = proptest::collection::vec(argument, 0..6);
    let environment = proptest::collection::btree_map(
        "[A-Z_][A-Z0-9_]{0,10}",
        any::<String>(),
        0..4,
    );
    ("[a-z]{1,8}", arguments, environment).prop_map(
        |(program, arguments, environment)| CommandSpecification {
            program,
            arguments,
            environment,
            working_directory: None,
        },
    )
}

pub fn wrap_in_container(
    settings: &ContainerSettings,
    command: &CommandSpecification,
    mounts: &WorkspaceMounts,
    network: &ContainerNetwork,
) -> Result<CommandSpecification, SandboxError> {
    wrap_in_sandbox(SandboxKind::Container, settings, command, mounts, network)
}
