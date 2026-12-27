use std::collections::BTreeSet;
use std::time::Duration;

use orchestration_api::routes::{
    SERVER_GROUP_FILE, SERVER_GROUP_FILES, WORKSPACE_ATTACHED_FILE,
};
use orchestration_api::server_group::StoredFile;
use orchestration_core::identifiers::{AttachedFileId, WorkspaceId};
use orchestration_security::attached_file_ids::check_attached_file;
use reqwest::Method;

use super::outgoing_request::OutgoingRequest;
use super::route_paths::fill_identifier_route;
use super::signed_server_client::SignedServerClient;
use crate::node_error::NodeError;

const WORKSPACE_PLACEHOLDER: &str = "workspace_id";
const FILE_PLACEHOLDER: &str = "file_id";
const FILE_TRANSFER_TIMEOUT: Duration = Duration::from_mins(5);

impl SignedServerClient<'_> {
    pub async fn save_attached_file(
        &self,
        workspace_id: WorkspaceId,
        file_id: AttachedFileId,
        sealed_contents: Vec<u8>,
    ) -> Result<(), NodeError> {
        let path = locate_file(WORKSPACE_ATTACHED_FILE, workspace_id, file_id);
        let request = OutgoingRequest::with_sealed_body(
            Method::PUT,
            &path,
            sealed_contents,
        );
        self.send_request(request.waiting_up_to(FILE_TRANSFER_TIMEOUT))
            .await?;
        Ok(())
    }

    pub async fn read_attached_file(
        &self,
        workspace_id: WorkspaceId,
        file_id: AttachedFileId,
    ) -> Result<Vec<u8>, NodeError> {
        let path = locate_file(WORKSPACE_ATTACHED_FILE, workspace_id, file_id);
        self.fetch_sealed_file(&path, file_id).await
    }

    pub async fn list_stored_files(
        &self,
    ) -> Result<BTreeSet<StoredFile>, NodeError> {
        self.fetch(SERVER_GROUP_FILES).await
    }

    pub async fn read_stored_file(
        &self,
        file: &StoredFile,
    ) -> Result<Vec<u8>, NodeError> {
        let path =
            locate_file(SERVER_GROUP_FILE, file.workspace_id, file.file_id);
        self.fetch_sealed_file(&path, file.file_id).await
    }

    async fn fetch_sealed_file(
        &self,
        path: &str,
        file_id: AttachedFileId,
    ) -> Result<Vec<u8>, NodeError> {
        let request = OutgoingRequest::without_body(Method::GET, path);
        let sealed_contents = self
            .send_request(request.waiting_up_to(FILE_TRANSFER_TIMEOUT))
            .await?;
        check_attached_file(file_id, &sealed_contents)?;
        Ok(sealed_contents)
    }
}

fn locate_file(
    route: &str,
    workspace_id: WorkspaceId,
    file_id: AttachedFileId,
) -> String {
    let workspace_route =
        fill_identifier_route(route, WORKSPACE_PLACEHOLDER, workspace_id.0);
    fill_identifier_route(&workspace_route, FILE_PLACEHOLDER, file_id.0)
}
