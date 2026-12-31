use std::path::Path;

use agon_shared::files::is_plain_absolute_path;

use super::placeholder_mount_options::describe_placeholder_mounts;
use super::sandbox::SandboxError;
use crate::agents::shared::{
    CONTAINER_WORKSPACE_DIRECTORY, ContainerMount, MountedThing,
    WorkspaceMounts,
};

const MOUNT_BREAKING_CHARACTERS: [char; 4] = [',', '"', '\n', '\r'];
const READ_ONLY_OPTION: &str = "readonly";

pub(super) fn describe_mounts(
    mounts: &WorkspaceMounts,
) -> Result<Vec<String>, SandboxError> {
    if breaks_mount_syntax(&mounts.task_folder) {
        let task_folder = mounts.task_folder.clone();
        return Err(SandboxError::UnsafeWorkspaceDirectory(task_folder));
    }

    let task_folder = mounts.task_folder.display().to_string();
    let mut descriptions =
        vec![bind_mount(&task_folder, CONTAINER_WORKSPACE_DIRECTORY)];
    for container_mount in &mounts.container_mounts {
        descriptions.push(describe_mount(container_mount)?);
    }
    descriptions.extend(describe_placeholder_mounts(mounts)?);
    Ok(descriptions)
}

fn describe_mount(mount: &ContainerMount) -> Result<String, SandboxError> {
    let seen_as = &mount.seen_as;
    match &mount.thing {
        MountedThing::Memory => Ok(memory_mount(seen_as)),
        MountedThing::Changeable(source) => {
            ensure_mountable(source)?;
            Ok(bind_mount(&source.display().to_string(), seen_as))
        }
        MountedThing::ReadOnly(source) => {
            ensure_mountable(source)?;
            let source = source.display().to_string();
            Ok(read_only_bind_mount(&source, seen_as))
        }
    }
}

fn ensure_mountable(source: &Path) -> Result<(), SandboxError> {
    if !is_plain_absolute_path(source) || breaks_mount_syntax(source) {
        return Err(SandboxError::UnsafeGitDirectory(source.to_path_buf()));
    }
    Ok(())
}

pub(super) fn read_only_bind_mount(source: &str, target: &str) -> String {
    format!("{},{READ_ONLY_OPTION}", bind_mount(source, target))
}

fn bind_mount(source: &str, target: &str) -> String {
    format!("type=bind,source={source},target={target}")
}

pub(super) fn volume_mount(volume: &str, target: &str) -> String {
    format!("type=volume,source={volume},target={target}")
}

pub(super) fn memory_mount(target: &str) -> String {
    format!("type=tmpfs,target={target}")
}

pub(super) fn breaks_mount_syntax(path: &Path) -> bool {
    path.display()
        .to_string()
        .contains(MOUNT_BREAKING_CHARACTERS)
}
