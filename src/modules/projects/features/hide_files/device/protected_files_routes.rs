use agon_shared::ids::WorkspaceId;
use reqwest::Method;

use crate::devices::{NodeError, SignedServerClient, fill_identifier_route};
use crate::projects::shared::{
    SetProtectedFilesRequest, WORKSPACE_PROTECTED_FILES,
};
use crate::workspaces::Workspace;

const WORKSPACE_PLACEHOLDER: &str = "workspace_id";

impl SignedServerClient<'_> {
    pub async fn set_protected_files(
        &self,
        workspace_id: WorkspaceId,
        request: &SetProtectedFilesRequest,
    ) -> Result<Workspace, NodeError> {
        let path = fill_identifier_route(
            WORKSPACE_PROTECTED_FILES,
            WORKSPACE_PLACEHOLDER,
            workspace_id.0,
        );
        self.exchange(Method::PUT, &path, request).await
    }
}
