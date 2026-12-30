use agon_shared::encryption::WorkspaceKeyChain;
use agon_shared::ids::{WorkflowId, WorkspaceId, generate_uuid};
use agon_shared::names::validate_name;
use agon_shared::scope::{WorkspaceScope, workspace_scope_includes};
use serde::Deserialize;
use serde_json::Value;

use super::workflow_logging::log_left_out_workflow;
use crate::workflows::features::design_workflow::{
    SaveWorkflowRequest, lay_out_workflow, reseal_workflow, seal_workflow,
};
use crate::workflows::shared::{
    AgentConnection, Workflow, WorkflowAgent, build_workflow_view,
    fingerprint_workflow, read_stored_workflow, show_workflow,
    validate_workflow,
};
use crate::workspaces::{UnreadableSealedText, list_current_keys};

use crate::devices::{DeviceSession, Node, NodeError, encode_reply};

pub const WORKFLOW_COMMAND_NAMES: [&str; 5] = [
    "list_workflows",
    "create_workflow",
    "save_workflow",
    "delete_workflow",
    "discard_workflow_change",
];

#[derive(Debug, Deserialize)]
#[serde(tag = "command", rename_all = "snake_case", deny_unknown_fields)]
pub enum WorkflowCommand {
    ListWorkflows {
        workspace_id: WorkspaceId,
    },
    CreateWorkflow {
        workspace_id: WorkspaceId,
        name: String,
        availability: WorkspaceScope,
        agents: Vec<WorkflowAgent>,
        connections: Vec<AgentConnection>,
    },
    SaveWorkflow {
        workspace_id: WorkspaceId,
        workflow: Workflow,
    },
    DeleteWorkflow {
        workflow_id: WorkflowId,
    },
    DiscardWorkflowChange {
        workflow_id: WorkflowId,
    },
}

pub async fn handle_workflow_command(
    node: &Node,
    command: WorkflowCommand,
) -> Result<Value, NodeError> {
    let session = node.open_session()?;
    let client = session.client();
    match command {
        WorkflowCommand::ListWorkflows { workspace_id } => {
            session.keyring.key_for(workspace_id)?;
            let devices = session.list_devices().await?;
            let mut workflow_views = Vec::new();
            for listing in client.list_workflows().await? {
                if !workspace_scope_includes(
                    &listing.workflow.availability,
                    workspace_id,
                ) {
                    continue;
                }
                let workflow_view =
                    build_workflow_view(&session.keyring, &listing, &devices);
                match workflow_view {
                    Ok(workflow_view) => workflow_views.push(workflow_view),
                    Err(UnreadableSealedText) => {
                        log_left_out_workflow(listing.workflow.id);
                    }
                }
            }
            encode_reply(&workflow_views)
        }
        WorkflowCommand::CreateWorkflow {
            workspace_id,
            name,
            availability,
            agents,
            connections,
        } => {
            let workflow = Workflow {
                id: WorkflowId(generate_uuid()),
                name,
                availability,
                agents,
                connections,
                signature: None,
            };
            let request =
                prepare_workflow_upload(&session, workspace_id, &workflow)?;
            client.create_workflow(&request).await?;
            encode_reply(&show_workflow(&session, &client, workflow.id).await?)
        }
        WorkflowCommand::SaveWorkflow {
            workspace_id,
            workflow,
        } => {
            let stored = read_stored_workflow(&client, workflow.id).await?;
            let request = prepare_workflow_resave(
                &session,
                workspace_id,
                &workflow,
                &stored.workflow,
            )?;
            client.update_workflow(workflow.id, &request).await?;
            let mut saved_view =
                show_workflow(&session, &client, workflow.id).await?;
            saved_view.fingerprint = fingerprint_workflow(&request.workflow);
            encode_reply(&saved_view)
        }
        WorkflowCommand::DeleteWorkflow { workflow_id } => {
            client.delete_workflow(workflow_id).await?;
            Ok(Value::Null)
        }
        WorkflowCommand::DiscardWorkflowChange { workflow_id } => {
            client.discard_workflow_change(workflow_id).await?;
            encode_reply(&show_workflow(&session, &client, workflow_id).await?)
        }
    }
}

pub(super) fn prepare_workflow_upload(
    session: &DeviceSession,
    workspace_id: WorkspaceId,
    workflow: &Workflow,
) -> Result<SaveWorkflowRequest, NodeError> {
    let (chains, arranged) =
        prepare_workflow_sealing(session, workspace_id, workflow)?;
    Ok(SaveWorkflowRequest {
        workflow: seal_workflow(&list_current_keys(&chains), &arranged)?,
    })
}

pub(super) fn prepare_workflow_resave(
    session: &DeviceSession,
    workspace_id: WorkspaceId,
    workflow: &Workflow,
    stored_workflow: &Workflow,
) -> Result<SaveWorkflowRequest, NodeError> {
    let (chains, arranged) =
        prepare_workflow_sealing(session, workspace_id, workflow)?;
    let resealed = reseal_workflow(&chains, &arranged, stored_workflow)?;
    Ok(SaveWorkflowRequest { workflow: resealed })
}

fn prepare_workflow_sealing<'session>(
    session: &'session DeviceSession,
    workspace_id: WorkspaceId,
    workflow: &Workflow,
) -> Result<(Vec<&'session WorkspaceKeyChain>, Workflow), NodeError> {
    validate_name(&workflow.name)?;
    validate_workflow(workflow)?;
    let availability = &workflow.availability;
    let chains = session
        .keyring
        .chains_for_scope(workspace_id, availability)?;
    Ok((chains, lay_out_workflow(workflow)))
}
