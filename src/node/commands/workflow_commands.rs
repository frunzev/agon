use agon_modules::workspaces::{UnreadableSealedText, list_current_keys};
use agon_shared::encryption::WorkspaceKeyChain;
use agon_shared::ids::{WorkflowId, WorkspaceId, generate_uuid};
use agon_shared::names::validate_name;
use agon_shared::scope::{WorkspaceScope, workspace_scope_includes};
use orchestration_api::catalog::{SaveWorkflowRequest, SignWorkflowRequest};
use orchestration_core::workflow::{AgentConnection, Workflow, WorkflowAgent};
use orchestration_core::workflow_document::render_workflow_document;
use orchestration_core::workflow_graph::validate_workflow;
use orchestration_core::workflow_layout::lay_out_workflow;
use orchestration_security::documents::sign_document;
use serde::Deserialize;
use serde_json::Value;

use super::workflow_logging::log_left_out_workflow;
use super::workflow_view::{
    WorkflowView, build_workflow_view, fingerprint_workflow,
    read_stored_workflow,
};
use crate::command_reply::encode_reply;
use crate::content_sealing::{open_workflow, reseal_workflow, seal_workflow};
use crate::node::{DeviceSession, Node};
use crate::node_error::NodeError;
use crate::server_client::SignedServerClient;

pub(super) const WORKFLOW_COMMAND_NAMES: [&str; 5] = [
    "list_workflows",
    "create_workflow",
    "save_workflow",
    "sign_workflow",
    "discard_workflow_change",
];

#[derive(Debug, Deserialize)]
#[serde(tag = "command", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum WorkflowCommand {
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
    SignWorkflow {
        workflow_id: WorkflowId,
        fingerprint: String,
    },
    DiscardWorkflowChange {
        workflow_id: WorkflowId,
    },
}

pub(super) async fn handle_workflow_command(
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
        WorkflowCommand::SignWorkflow {
            workflow_id,
            fingerprint,
        } => {
            let stored = read_stored_workflow(&client, workflow_id).await?;
            if fingerprint_workflow(&stored.workflow) != fingerprint {
                return Err(NodeError::ChangedApproval);
            }
            sign_workflow(&session, &client, &stored.workflow).await?;
            encode_reply(&show_workflow(&session, &client, workflow_id).await?)
        }
        WorkflowCommand::DiscardWorkflowChange { workflow_id } => {
            client.discard_workflow_change(workflow_id).await?;
            encode_reply(&show_workflow(&session, &client, workflow_id).await?)
        }
    }
}

pub(super) async fn show_workflow(
    session: &DeviceSession,
    client: &SignedServerClient<'_>,
    workflow_id: WorkflowId,
) -> Result<WorkflowView, NodeError> {
    let stored_workflow = read_stored_workflow(client, workflow_id).await?;
    let devices = session.list_devices().await?;
    let workflow_view =
        build_workflow_view(&session.keyring, &stored_workflow, &devices)?;
    Ok(workflow_view)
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

pub(super) async fn sign_workflow(
    session: &DeviceSession,
    client: &SignedServerClient<'_>,
    sealed_workflow: &Workflow,
) -> Result<(), NodeError> {
    let opened_workflow = open_workflow(&session.keyring, sealed_workflow)?;
    validate_workflow(&opened_workflow)?;

    let sealed_document = render_workflow_document(sealed_workflow);
    let request = SignWorkflowRequest {
        signature: sign_document(&session.identity, &sealed_document),
    };
    client.sign_workflow(sealed_workflow.id, &request).await
}
