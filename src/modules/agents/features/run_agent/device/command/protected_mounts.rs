use agon_shared::policies::ProtectedFiles;
use tokio::task::spawn_blocking;

use crate::agents::features::run_agent::{
    cover_protected_files, disguise_git_folders,
};
use crate::agents::shared::{SandboxKind, WorkspaceMounts};
use crate::tasks::RunError;

pub async fn hide_protected_files(
    sandbox_kind: SandboxKind,
    mounts: &WorkspaceMounts,
    protected_files: &ProtectedFiles,
) -> Result<WorkspaceMounts, RunError> {
    if sandbox_kind != SandboxKind::Container {
        return Ok(mounts.clone());
    }

    let visible_mounts = mounts.clone();
    let protected = protected_files.clone();
    let covering = spawn_blocking(move || {
        let covered = cover_protected_files(&visible_mounts, &protected)?;
        disguise_git_folders(&covered)
    });
    covering.await?.map_err(RunError::ProtectedFilesNotHidden)
}
