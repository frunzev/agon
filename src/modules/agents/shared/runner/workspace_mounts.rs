use std::path::PathBuf;

use crate::agents::shared::SandboxKind;

pub const CONTAINER_WORKSPACE_DIRECTORY: &str = "/workspace";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WorkspaceMounts {
    pub task_folder: PathBuf,
    pub project_folders: Vec<String>,
    pub git_directories: Vec<PathBuf>,
    pub placeholder_mounts: Vec<PlaceholderMount>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlaceholderMount {
    pub covered_path: PathBuf,
    pub placeholder: PathBuf,
}

#[must_use]
pub fn locate_task_folder_seen_by_agent(
    sandbox: SandboxKind,
    mounts: &WorkspaceMounts,
) -> PathBuf {
    match sandbox {
        SandboxKind::LocalProcess => mounts.task_folder.clone(),
        SandboxKind::Container | SandboxKind::MicroVirtualMachine => {
            PathBuf::from(CONTAINER_WORKSPACE_DIRECTORY)
        }
    }
}
