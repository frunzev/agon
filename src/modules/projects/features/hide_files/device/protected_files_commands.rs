use agon_shared::ids::WorkspaceId;
use agon_shared::policies::ProtectedFiles;
use serde::Deserialize;
use serde_json::Value;

use crate::devices::{Node, NodeError, encode_reply};
use crate::workspaces::prove_protection;

use crate::projects::features::hide_files::validate_protected_files;
use crate::projects::shared::SetProtectedFilesRequest;

pub const PROTECTED_FILES_COMMAND_NAMES: [&str; 2] =
    ["set_protected_files", "reset_protected_files"];

#[derive(Debug, Deserialize)]
#[serde(tag = "command", rename_all = "snake_case", deny_unknown_fields)]
pub enum ProtectedFilesCommand {
    SetProtectedFiles {
        workspace_id: WorkspaceId,
        patterns: Vec<String>,
    },
    ResetProtectedFiles {
        workspace_id: WorkspaceId,
    },
}

pub async fn handle_protected_files_command(
    node: &Node,
    command: ProtectedFilesCommand,
) -> Result<Value, NodeError> {
    let (workspace_id, protected_files) = match command {
        ProtectedFilesCommand::SetProtectedFiles {
            workspace_id,
            patterns,
        } => (workspace_id, ProtectedFiles { patterns }),
        ProtectedFilesCommand::ResetProtectedFiles { workspace_id } => {
            (workspace_id, ProtectedFiles::default())
        }
    };
    validate_protected_files(&protected_files)?;

    let session = node.open_session()?;
    let proving = prove_protection(&session, workspace_id, &protected_files);
    let request = SetProtectedFilesRequest {
        proof: Some(proving.await?),
        protected_files,
    };
    let workspace = session
        .client()
        .set_protected_files(workspace_id, &request)
        .await?;
    encode_reply(&workspace)
}
