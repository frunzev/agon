use std::slice;

use orchestration_api::catalog::{
    AddWorkspaceDeviceRequest, ChangeWorkspaceApprovalPolicyRequest,
    CreateWorkspaceRequest, RenameWorkspaceRequest,
};
use orchestration_core::approval::ApprovalPolicy;
use orchestration_core::device::{Device, DeviceRole};
use orchestration_core::identifiers::{DeviceId, WorkspaceId, generate_uuid};
use orchestration_core::library::Skill;
use orchestration_core::naming::validate_name;
use orchestration_core::scope::Scope;
use orchestration_core::workspace::{Project, Workspace};
use orchestration_security::sealing::WorkspaceKey;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::device_role_change::change_device_role;
use crate::command_reply::encode_reply;
use crate::content_sealing::{
    KeyRecipient, WorkspaceKeyring, hand_over_key, hand_over_new_key,
    open_skill, share_skill,
};
use crate::device_roles::can_run_tasks;
use crate::device_trust::approve_revocation;
use crate::node::{DeviceSession, Node};
use crate::node_error::NodeError;
use crate::peer_trust::trusted_peer_address;

pub(super) const DEVICE_COMMAND_NAMES: [&str; 10] = [
    "list_devices",
    "revoke_device",
    "change_device_role",
    "list_workspaces",
    "create_workspace",
    "rename_workspace",
    "change_workspace_approval_policy",
    "add_device_to_workspace",
    "remove_device_from_workspace",
    "list_audit",
];

#[derive(Debug, Deserialize)]
#[serde(tag = "command", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum DeviceCommand {
    ListDevices {},
    RevokeDevice {
        device_id: DeviceId,
    },
    ChangeDeviceRole {
        device_id: DeviceId,
        role: DeviceRole,
    },
    ListWorkspaces {},
    CreateWorkspace {
        name: String,
    },
    RenameWorkspace {
        workspace_id: WorkspaceId,
        name: String,
    },
    ChangeWorkspaceApprovalPolicy {
        workspace_id: WorkspaceId,
        approval_policy: ApprovalPolicy,
    },
    AddDeviceToWorkspace {
        workspace_id: WorkspaceId,
        device_id: DeviceId,
    },
    RemoveDeviceFromWorkspace {
        workspace_id: WorkspaceId,
        device_id: DeviceId,
    },
    ListAudit {},
}

#[derive(Debug, Serialize)]
struct DeviceView {
    device: Device,
    is_this_device: bool,
    workspace_names: Vec<String>,
    peer_address_verified: bool,
}

#[derive(Debug, Serialize)]
struct WorkspaceView {
    workspace: Workspace,
    project_count: usize,
    runner_count: usize,
}

pub(super) async fn handle_device_command(
    node: &Node,
    command: DeviceCommand,
) -> Result<Value, NodeError> {
    let session = node.open_session()?;
    let client = session.client();
    match command {
        DeviceCommand::ListDevices {} => {
            let devices = session.list_devices().await?;
            let workspaces = client.list_workspaces().await?;
            encode_reply(&build_device_views(&session, &devices, &workspaces))
        }
        DeviceCommand::RevokeDevice { device_id } => {
            let request = approve_revocation(&session.identity, &device_id);
            client.revoke_device(&device_id, &request).await?;
            session.trusted_devices.remove(&device_id)?;
            Ok(Value::Null)
        }
        DeviceCommand::ChangeDeviceRole { device_id, role } => {
            change_device_role(node, &session, &device_id, role).await?;
            Ok(Value::Null)
        }
        DeviceCommand::ListWorkspaces {} => {
            let workspaces = client.list_workspaces().await?;
            let projects = client.list_projects().await?;
            let devices = session.list_devices().await?;
            encode_reply(&build_workspace_views(
                &workspaces,
                &projects,
                &devices,
            ))
        }
        DeviceCommand::CreateWorkspace { name } => {
            encode_reply(&create_workspace(node, &session, name).await?)
        }
        DeviceCommand::RenameWorkspace { workspace_id, name } => {
            validate_name(&name)?;
            let request = RenameWorkspaceRequest { name };
            let workspace =
                client.rename_workspace(workspace_id, &request).await?;
            encode_reply(&workspace)
        }
        DeviceCommand::ChangeWorkspaceApprovalPolicy {
            workspace_id,
            approval_policy,
        } => {
            let request =
                ChangeWorkspaceApprovalPolicyRequest { approval_policy };
            let workspace = client
                .change_workspace_approval_policy(workspace_id, &request)
                .await?;
            encode_reply(&workspace)
        }
        DeviceCommand::AddDeviceToWorkspace {
            workspace_id,
            device_id,
        } => {
            let devices = session.list_devices().await?;
            let device = find_device(&devices, &device_id)?;
            let sender = &session.identity;
            let recipient = KeyRecipient::from(device);
            let workspace_key = session.keyring.key_for(workspace_id)?;
            let sealed_workspace_key =
                hand_over_key(sender, recipient, workspace_id, workspace_key)?;
            let request = AddWorkspaceDeviceRequest {
                device_id,
                sealed_workspace_key,
            };
            client.add_workspace_device(workspace_id, &request).await?;
            Ok(Value::Null)
        }
        DeviceCommand::RemoveDeviceFromWorkspace {
            workspace_id,
            device_id,
        } => {
            client
                .remove_workspace_device(workspace_id, &device_id)
                .await?;
            Ok(Value::Null)
        }
        DeviceCommand::ListAudit {} => {
            encode_reply(&client.read_audit().await?)
        }
    }
}

pub(super) fn find_device<'devices>(
    devices: &'devices [Device],
    device_id: &DeviceId,
) -> Result<&'devices Device, NodeError> {
    devices
        .iter()
        .find(|device| &device.id == device_id)
        .ok_or_else(|| NodeError::NotFound {
            kind: "device",
            identifier: device_id.0.clone(),
        })
}

fn build_device_views(
    session: &DeviceSession,
    devices: &[Device],
    workspaces: &[Workspace],
) -> Vec<DeviceView> {
    let this_device_id = session.identity.device_id();
    let mut device_views = Vec::new();
    for device in devices {
        let mut workspace_names = Vec::new();
        for workspace in workspaces {
            if device.workspaces.contains(&workspace.id) {
                workspace_names.push(workspace.name.clone());
            }
        }
        device_views.push(DeviceView {
            device: device.clone(),
            is_this_device: device.id == this_device_id,
            workspace_names,
            peer_address_verified: trusted_peer_address(device).is_ok(),
        });
    }
    device_views
}

fn build_workspace_views(
    workspaces: &[Workspace],
    projects: &[Project],
    devices: &[Device],
) -> Vec<WorkspaceView> {
    let mut workspace_views = Vec::new();
    for workspace in workspaces {
        let project_count = projects
            .iter()
            .filter(|project| project.workspace_id == workspace.id)
            .count();
        let runner_count = devices
            .iter()
            .filter(|device| device.workspaces.contains(&workspace.id))
            .filter(|device| !device.revoked && can_run_tasks(device.role))
            .count();
        workspace_views.push(WorkspaceView {
            workspace: workspace.clone(),
            project_count,
            runner_count,
        });
    }
    workspace_views
}

async fn share_skills_everywhere(
    session: &DeviceSession,
    workspace_key: &WorkspaceKey,
) -> Result<Vec<Skill>, NodeError> {
    let mut shared_skills = Vec::new();
    for skill in session.client().list_skills().await? {
        if skill.scope == Scope::everywhere()
            && let Ok(opened) = open_skill(&session.keyring, &skill)
        {
            shared_skills.push(share_skill(workspace_key, &skill, &opened)?);
        }
    }
    Ok(shared_skills)
}

async fn create_workspace(
    node: &Node,
    session: &DeviceSession,
    name: String,
) -> Result<Workspace, NodeError> {
    validate_name(&name)?;
    let workspace_id = WorkspaceId(generate_uuid());
    let sealed_workspace_key =
        hand_over_new_key(&session.identity, workspace_id)?;
    let new_keyring = WorkspaceKeyring::open_sealed_keys(
        &session.identity,
        slice::from_ref(&sealed_workspace_key),
    )?;
    let workspace_key = new_keyring.key_for(workspace_id)?;
    let request = CreateWorkspaceRequest {
        name,
        shared_skills: share_skills_everywhere(session, workspace_key).await?,
        sealed_workspace_key,
    };

    session.client().create_workspace(&request).await?;
    let fresh_account = node.refresh_saved_account(session).await?;

    let created_workspace = fresh_account
        .workspaces
        .into_iter()
        .find(|workspace| workspace.id == workspace_id);
    created_workspace.ok_or_else(|| NodeError::NotFound {
        kind: "workspace",
        identifier: workspace_id.0.to_string(),
    })
}
