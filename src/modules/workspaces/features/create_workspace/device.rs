use std::slice::from_ref;

use agon_shared::encryption::WorkspaceKey;
use agon_shared::ids::{WorkspaceId, generate_uuid};
use agon_shared::names::validate_name;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::workspaces::features::create_workspace::{
    CreateWorkspaceRequest, RenameWorkspaceRequest, WORKSPACE, WORKSPACE_NAME,
    WORKSPACES,
};
use crate::workspaces::shared::{
    AccountServer, AccountUpdates, DeviceProblem, OwnKeys, RequestMethod,
    ServerRequest, Workspace, WorkspaceKeyring, WorkspaceSession, ask_for,
    hand_over_new_key, list_proven_devices, name_workspace_path,
    sign_first_settings,
};

const WORKSPACE_KIND: &str = "workspace";

pub const CREATE_WORKSPACE_COMMAND_NAMES: [&str; 4] = [
    "list_workspaces",
    "create_workspace",
    "rename_workspace",
    "delete_workspace",
];

pub trait SharedSkills {
    type Skills: Serialize + Send + Sync;

    fn share_skills_with(
        &self,
        workspace_key: &WorkspaceKey,
    ) -> impl Future<Output = Result<Self::Skills, DeviceProblem>> + Send;
}

pub trait ProjectPlaces {
    fn list_project_workspaces(
        &self,
    ) -> impl Future<Output = Result<Vec<WorkspaceId>, DeviceProblem>> + Send;
}

#[derive(Debug, Deserialize)]
#[serde(tag = "command", rename_all = "snake_case", deny_unknown_fields)]
pub enum CreateWorkspaceCommand {
    ListWorkspaces {},
    CreateWorkspace {
        name: String,
    },
    RenameWorkspace {
        workspace_id: WorkspaceId,
        name: String,
    },
    DeleteWorkspace {
        workspace_id: WorkspaceId,
    },
}

#[derive(Debug, Serialize)]
struct WorkspaceView {
    workspace: Workspace,
    project_count: usize,
    runner_count: usize,
}

pub async fn answer_create_workspace_command<Desk>(
    desk: &Desk,
    command: CreateWorkspaceCommand,
) -> Result<Value, DeviceProblem>
where
    Desk: AccountUpdates<Session: SharedSkills + ProjectPlaces>,
{
    let session = desk.open_session()?;
    let reply = match command {
        CreateWorkspaceCommand::ListWorkspaces {} => {
            serde_json::to_value(list_workspace_views(&session).await?)
        }
        CreateWorkspaceCommand::CreateWorkspace { name } => {
            serde_json::to_value(create_workspace(desk, &session, name).await?)
        }
        CreateWorkspaceCommand::RenameWorkspace { workspace_id, name } => {
            serde_json::to_value(
                rename_workspace(&session, workspace_id, name).await?,
            )
        }
        CreateWorkspaceCommand::DeleteWorkspace { workspace_id } => {
            delete_workspace(&session, workspace_id).await?;
            Ok(Value::Null)
        }
    };
    Ok(reply?)
}

pub async fn list_workspaces(
    server: &impl AccountServer,
) -> Result<Vec<Workspace>, DeviceProblem> {
    let request = ServerRequest::without_body(RequestMethod::Get, WORKSPACES);
    ask_for(server, request).await
}

async fn list_workspace_views(
    session: &(impl WorkspaceSession + ProjectPlaces),
) -> Result<Vec<WorkspaceView>, DeviceProblem> {
    let workspaces = list_workspaces(session).await?;
    let project_workspaces = session.list_project_workspaces().await?;
    let devices = list_proven_devices(session).await?;

    let mut workspace_views = Vec::new();
    for workspace in workspaces {
        let project_count = project_workspaces
            .iter()
            .filter(|workspace_id| **workspace_id == workspace.id)
            .count();
        let runner_count = devices
            .iter()
            .filter(|device| {
                device.is_runner && device.is_member(workspace.id)
            })
            .count();
        workspace_views.push(WorkspaceView {
            workspace,
            project_count,
            runner_count,
        });
    }
    Ok(workspace_views)
}

async fn create_workspace<Desk>(
    desk: &Desk,
    session: &Desk::Session,
    name: String,
) -> Result<Workspace, DeviceProblem>
where
    Desk: AccountUpdates<Session: SharedSkills>,
{
    validate_name(&name)?;
    let workspace_id = WorkspaceId(generate_uuid());
    let sealed_workspace_key =
        hand_over_new_key(session.identity(), workspace_id)?;
    let new_keyring = WorkspaceKeyring::open_sealed_keys(
        session.identity(),
        from_ref(&sealed_workspace_key),
    )?;
    let workspace_key = new_keyring.key_for(workspace_id)?;
    let request = CreateWorkspaceRequest {
        name,
        shared_skills: session.share_skills_with(workspace_key).await?,
        sealed_workspace_key,
        proofs: sign_first_settings(
            session.identity(),
            workspace_id,
            Utc::now(),
        )?,
    };

    let request =
        ServerRequest::with_body(RequestMethod::Post, WORKSPACES, &request)?;
    session.ask(request).await?;
    let fresh_account = desk.refresh_account(session).await?;

    let created_workspace = fresh_account
        .workspaces
        .into_iter()
        .find(|workspace| workspace.id == workspace_id);
    created_workspace.ok_or_else(|| DeviceProblem::NotFound {
        kind: WORKSPACE_KIND,
        identifier: workspace_id.0.to_string(),
    })
}

async fn rename_workspace(
    server: &impl AccountServer,
    workspace_id: WorkspaceId,
    name: String,
) -> Result<Workspace, DeviceProblem> {
    validate_name(&name)?;
    let path = name_workspace_path(WORKSPACE_NAME, workspace_id);
    let body = RenameWorkspaceRequest { name };
    let request = ServerRequest::with_body(RequestMethod::Put, &path, &body)?;
    ask_for(server, request).await
}

async fn delete_workspace(
    server: &impl AccountServer,
    workspace_id: WorkspaceId,
) -> Result<(), DeviceProblem> {
    let path = name_workspace_path(WORKSPACE, workspace_id);
    let request = ServerRequest::without_body(RequestMethod::Delete, &path);
    server.ask(request).await?;
    Ok(())
}
