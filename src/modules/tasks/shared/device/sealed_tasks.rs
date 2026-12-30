use agon_shared::encryption::{WorkspaceKey, seal_name, seal_text};

use crate::devices::NodeError;
use crate::tasks::shared::Task;
use crate::workspaces::{UnreadableSealedText, WorkspaceKeyring};

pub fn seal_task(
    workspace_key: &WorkspaceKey,
    task: &Task,
) -> Result<Task, NodeError> {
    Ok(Task {
        title: seal_name(&[workspace_key], &task.title)?,
        details: seal_text(workspace_key, &task.details)?,
        ..task.clone()
    })
}

pub fn open_task(
    keyring: &WorkspaceKeyring,
    task: &Task,
) -> Result<Task, UnreadableSealedText> {
    Ok(Task {
        title: keyring.open_name(&task.title)?,
        details: keyring.open_text(&task.details)?,
        ..task.clone()
    })
}
