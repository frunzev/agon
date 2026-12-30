use std::path::{Path, PathBuf};

use agon_shared::content::read_image_dimensions;
use agon_shared::ids::{AttachedFileId, WorkspaceId};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde::Deserialize;
use serde_json::Value;

use crate::devices::{Node, NodeError, encode_reply};
use crate::projects::FilePreview;

use crate::tasks::features::run_task::{
    AttachedFile, MAXIMUM_ATTACHED_FILE_BYTES, clean_file_name,
    derive_attached_file_id,
};

pub const ATTACHED_FILE_COMMAND_NAMES: [&str; 2] =
    ["attach_file", "read_attached_picture"];
const BYTES_IN_MEGABYTE: u64 = 1024 * 1024;

#[derive(Debug, Deserialize)]
#[serde(tag = "command", rename_all = "snake_case", deny_unknown_fields)]
pub enum AttachedFileCommand {
    AttachFile {
        workspace_id: WorkspaceId,
        path: PathBuf,
    },
    ReadAttachedPicture {
        workspace_id: WorkspaceId,
        file_id: AttachedFileId,
    },
}

pub async fn handle_attached_file_command(
    node: &Node,
    command: AttachedFileCommand,
) -> Result<Value, NodeError> {
    match command {
        AttachedFileCommand::AttachFile { workspace_id, path } => {
            encode_reply(&attach_file(node, workspace_id, &path).await?)
        }
        AttachedFileCommand::ReadAttachedPicture {
            workspace_id,
            file_id,
        } => encode_reply(&read_picture(node, workspace_id, file_id).await?),
    }
}

async fn attach_file(
    node: &Node,
    workspace_id: WorkspaceId,
    path: &Path,
) -> Result<AttachedFile, NodeError> {
    let name = read_file_name(path);
    let contents = read_contents(path, &name)?;

    let session = node.open_session()?;
    let workspace_key = session.keyring.key_for(workspace_id)?;
    let sealed_contents = workspace_key.encrypt(&contents)?;
    let id = derive_attached_file_id(&sealed_contents);
    session
        .client()
        .save_attached_file(workspace_id, id, sealed_contents)
        .await?;
    Ok(AttachedFile { id, name })
}

async fn read_picture(
    node: &Node,
    workspace_id: WorkspaceId,
    file_id: AttachedFileId,
) -> Result<FilePreview, NodeError> {
    let session = node.open_session()?;
    let chain = session.keyring.chain_for(workspace_id)?;
    let client = session.client();
    let sealed_contents =
        client.read_attached_file(workspace_id, file_id).await?;
    let contents = chain.decrypt(&sealed_contents)?;
    Ok(describe_picture(&contents))
}

fn describe_picture(contents: &[u8]) -> FilePreview {
    let Some(dimensions) = read_image_dimensions(contents) else {
        return FilePreview::Binary;
    };
    if dimensions.has_too_many_points() {
        return FilePreview::TooLarge;
    }
    FilePreview::Image {
        width: dimensions.width,
        height: dimensions.height,
        base64_content: STANDARD.encode(contents),
    }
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
