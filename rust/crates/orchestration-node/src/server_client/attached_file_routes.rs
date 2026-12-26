use std::time::Duration;

use orchestration_api::routes::WORKSPACE_ATTACHED_FILE;
use orchestration_core::identifiers::{AttachedFileId, WorkspaceId};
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
        let path = locate_file(workspace_id, file_id);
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
        let path = locate_file(workspace_id, file_id);
        let request = OutgoingRequest::without_body(Method::GET, &path);
        self.send_request(request.waiting_up_to(FILE_TRANSFER_TIMEOUT))
            .await
    }
}

fn locate_file(workspace_id: WorkspaceId, file_id: AttachedFileId) -> String {
    let workspace_route = fill_identifier_route(
        WORKSPACE_ATTACHED_FILE,
        WORKSPACE_PLACEHOLDER,
        workspace_id.0,
    );
    fill_identifier_route(&workspace_route, FILE_PLACEHOLDER, file_id.0)
}
