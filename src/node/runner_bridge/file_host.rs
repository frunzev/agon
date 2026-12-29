use std::path::Path;

use agon_modules::workspaces::list_workspaces;
use agon_shared::encryption::ENDPOINT_PUBLIC_KEY_LENGTH;
use agon_shared::policies::ProtectedFiles;
use orchestration_core::workspace::Project;

use super::file_readers::check_file_reader;
use super::node_runner_server::NodeRunnerServer;
use super::repository_copies::{RepositoryCopies, find_own_folder};
use crate::live_link_messages::{
    FileAnswer, FileRequest, RepositoryReference,
};
use crate::node::DeviceSession;
use crate::node_error::NodeError;

pub(super) async fn authorize_file_reader(
    server: &NodeRunnerServer,
    reader_key: &[u8; ENDPOINT_PUBLIC_KEY_LENGTH],
    repository: &RepositoryReference,
) -> Result<(DeviceSession, Vec<Project>), NodeError> {
    let node = server.node();
    let asked = node.ask_with_current_keys(|session| async move {
        let devices = session.list_devices().await?;
        let projects = session.list_projects().await?;
        Ok((session, devices, projects))
    });
    let (session, devices, projects) = asked.await?;
    let runner_id = &session.account.device.id;
    check_file_reader(&devices, runner_id, &projects, reader_key, repository)?;
    Ok((session, projects))
}

pub(crate) async fn read_repository_copy(
    session: &DeviceSession,
    projects: &[Project],
    cache_root: &Path,
    request: FileRequest,
) -> Result<FileAnswer, NodeError> {
    let repository = request.repository();
    let address = &repository.address;
    let device_id = &session.account.device.id;
    let own_folder = find_own_folder(device_id, address)?;
    let protected =
        read_protected_files(session, projects, repository).await?;
    let copies = match own_folder {
        Some(folder) => RepositoryCopies::with_own_folder(
            cache_root, address, folder, protected,
        )?,
        None => RepositoryCopies::cached_only(cache_root, address, protected),
    };
    tokio::task::spawn_blocking(move || copies.answer(request)).await?
}

async fn read_protected_files(
    session: &DeviceSession,
    projects: &[Project],
    repository: &RepositoryReference,
) -> Result<ProtectedFiles, NodeError> {
    let project = projects
        .iter()
        .find(|project| project.id == repository.project_id)
        .ok_or(NodeError::UntrustedFileReader)?;
    let workspaces = list_workspaces(session).await?;
    let workspace = workspaces
        .into_iter()
        .find(|workspace| workspace.id == project.workspace_id)
        .ok_or(NodeError::UntrustedFileReader)?;
    Ok(workspace.protected_files)
}
