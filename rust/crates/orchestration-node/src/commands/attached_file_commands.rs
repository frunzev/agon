use std::path::{Path, PathBuf};

use orchestration_core::attached_files::{
    AttachedFile, MAXIMUM_ATTACHED_FILE_BYTES, clean_file_name,
};
use orchestration_core::identifiers::{
    AttachedFileId, WorkspaceId, generate_uuid,
};
use serde::Deserialize;
use serde_json::Value;

use crate::command_reply::encode_reply;
use crate::node::Node;
use crate::node_error::NodeError;

pub(super) const ATTACHED_FILE_COMMAND_NAMES: [&str; 1] = ["attach_file"];
const BYTES_IN_MEGABYTE: u64 = 1024 * 1024;

#[derive(Debug, Deserialize)]
#[serde(tag = "command", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum AttachedFileCommand {
    AttachFile {
        workspace_id: WorkspaceId,
        path: PathBuf,
    },
}

pub(super) async fn handle_attached_file_command(
    node: &Node,
    command: AttachedFileCommand,
) -> Result<Value, NodeError> {
    let AttachedFileCommand::AttachFile { workspace_id, path } = command;
    let file = AttachedFile {
        id: AttachedFileId(generate_uuid()),
        name: read_file_name(&path),
    };
    let contents = read_contents(&path, &file.name)?;

    let session = node.open_session()?;
    let workspace_key = session.keyring.key_for(workspace_id)?;
    let sealed_contents = workspace_key.encrypt(&contents)?;
    session
        .client()
        .save_attached_file(workspace_id, file.id, sealed_contents)
        .await?;
    encode_reply(&file)
}

fn read_file_name(path: &Path) -> String {
    let name = path.file_name().unwrap_or_default();
    clean_file_name(&name.to_string_lossy())
}

fn read_contents(path: &Path, name: &str) -> Result<Vec<u8>, NodeError> {
    let metadata = std::fs::metadata(path)?;
    if !metadata.is_file() {
        return Err(NodeError::AttachedFolder(name.to_owned()));
    }
    if metadata.len() > MAXIMUM_ATTACHED_FILE_BYTES {
        return Err(NodeError::AttachedFileTooLarge {
            name: name.to_owned(),
            limit: MAXIMUM_ATTACHED_FILE_BYTES / BYTES_IN_MEGABYTE,
        });
    }
    Ok(std::fs::read(path)?)
}
