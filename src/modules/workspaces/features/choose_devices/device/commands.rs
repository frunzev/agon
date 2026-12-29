use agon_shared::ids::{DeviceId, WorkspaceId};
use serde::Deserialize;
use serde_json::Value;

use super::key_changes::replace_key_without;
use crate::workspaces::features::choose_devices::{
    AddWorkspaceDeviceRequest, WORKSPACE_DEVICE, WORKSPACE_DEVICES,
};
use crate::workspaces::shared::{
    AccountServer, AccountUpdates, DeviceProblem, KeyRecipient, KeySafe,
    KeyTrust, OwnKeys, RequestMethod, ServerRequest, WorkspaceSession,
    hand_over_key, list_proven_devices, name_member_path, name_workspace_path,
};

const DEVICE_KIND: &str = "device";

pub const CHOOSE_DEVICES_COMMAND_NAMES: [&str; 2] =
    ["add_device_to_workspace", "remove_device_from_workspace"];

#[derive(Debug, Deserialize)]
#[serde(tag = "command", rename_all = "snake_case", deny_unknown_fields)]
pub enum ChooseDevicesCommand {
    AddDeviceToWorkspace {
        workspace_id: WorkspaceId,
        device_id: DeviceId,
    },
    RemoveDeviceFromWorkspace {
        workspace_id: WorkspaceId,
        device_id: DeviceId,
    },
}

pub async fn answer_choose_devices_command<Desk>(
    desk: &Desk,
    command: ChooseDevicesCommand,
) -> Result<Value, DeviceProblem>
where
    Desk: AccountUpdates + KeySafe + KeyTrust,
{
    let session = desk.open_session()?;
    match command {
        ChooseDevicesCommand::AddDeviceToWorkspace {
            workspace_id,
            device_id,
        } => add_device(&session, workspace_id, device_id).await?,
        ChooseDevicesCommand::RemoveDeviceFromWorkspace {
            workspace_id,
            device_id,
        } => remove_device(desk, &session, workspace_id, &device_id).await?,
    }
    Ok(Value::Null)
}

async fn add_device(
    session: &impl WorkspaceSession,
    workspace_id: WorkspaceId,
    device_id: DeviceId,
) -> Result<(), DeviceProblem> {
    let devices = list_proven_devices(session).await?;
    let device = devices
        .iter()
        .find(|device| device.id == device_id)
        .ok_or_else(|| DeviceProblem::NotFound {
            kind: DEVICE_KIND,
            identifier: device_id.0.clone(),
        })?;
    let sealed_workspace_key = hand_over_key(
        session.identity(),
        KeyRecipient::from(device),
        workspace_id,
        session.keyring().chain_for(workspace_id)?,
    )?;
    let request = AddWorkspaceDeviceRequest {
        device_id,
        sealed_workspace_key,
    };
    send_workspace_key(session, workspace_id, &request).await
}

pub async fn send_workspace_key(
    server: &impl AccountServer,
    workspace_id: WorkspaceId,
    request: &AddWorkspaceDeviceRequest,
) -> Result<(), DeviceProblem> {
    let path = name_workspace_path(WORKSPACE_DEVICES, workspace_id);
    let request =
        ServerRequest::with_body(RequestMethod::Post, &path, request)?;
    server.ask(request).await?;
    Ok(())
}

async fn remove_device<Desk>(
    desk: &Desk,
    session: &Desk::Session,
    workspace_id: WorkspaceId,
    device_id: &DeviceId,
) -> Result<(), DeviceProblem>
where
    Desk: AccountUpdates + KeySafe + KeyTrust,
{
    let path = name_member_path(WORKSPACE_DEVICE, workspace_id, device_id)?;
    let request = ServerRequest::without_body(RequestMethod::Delete, &path);
    session.ask(request).await?;
    if *device_id == session.identity().device_id() {
        desk.refresh_account(session).await?;
        return Ok(());
    }
    replace_key_without(desk, workspace_id, device_id).await
}
