use std::path::Path;

use orchestration_core::peer_address::ENDPOINT_PUBLIC_KEY_LENGTH;
use orchestration_core::protected_files::ProtectedFiles;
use orchestration_core::workspace::Project;

use super::file_readers::check_file_reader;
use super::node_runner_server::NodeRunnerServer;
use super::repository_copies::{RepositoryCopies, find_own_folder};
use crate::live_link_messages::{
    FileAnswer, FileRequest, RepositoryReference,
};
use crate::node::DeviceSession;
use crate::node_error::NodeError;

pub(crate) async fn answer_file_request(
    server: &NodeRunnerServer,
    cache_root: &Path,
    reader_key: &[u8; ENDPOINT_PUBLIC_KEY_LENGTH],
    request: FileRequest,
) -> Result<FileAnswer, NodeError> {
    let session = server.node().open_session()?;
    let client = session.client();
    let devices = session.list_devices().await?;
    let projects = client.list_projects().await?;
    let runner_id = &session.account.device.id;
    let repository = request.repository();
    check_file_reader(&devices, runner_id, &projects, reader_key, repository)?;
    read_repository_copy(&session, &projects, cache_root, request).await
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
    let copies = match find_own_folder(device_id, address)? {
        Some(folder) => {
            let protected =
                read_protected_files(session, projects, repository).await?;
            RepositoryCopies::with_own_folder(
                cache_root, address, folder, protected,
            )?
        }
        None => RepositoryCopies::cached_only(cache_root, address),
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
    let workspaces = session.client().list_workspaces().await?;
    let workspace = workspaces
        .into_iter()
        .find(|workspace| workspace.id == project.workspace_id)
        .ok_or(NodeError::UntrustedFileReader)?;
    Ok(workspace.protected_files)
}
