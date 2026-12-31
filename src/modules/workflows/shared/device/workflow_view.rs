use agon_shared::content::{DiffLine, diff_lines};
use agon_shared::encryption::fingerprint_shown_content;
use agon_shared::ids::{DeviceId, WorkflowId};
use chrono::{DateTime, Utc};
use serde::Serialize;

use super::sealed_document::open_sealed_document;
use super::sealed_workflows::open_workflow;
use crate::workflows::shared::{
    SignatureState, Workflow, WorkflowDocument, WorkflowListing,
    WorkflowSignature, agents_in_order, read_document_state,
    render_workflow_document,
};
use crate::workspaces::{UnreadableSealedText, WorkspaceKeyring};

use crate::devices::{Device, DeviceSession, NodeError, SignedServerClient};

#[derive(Debug, Serialize)]
pub struct WorkflowView {
    workflow: Workflow,
    agent_names: Vec<String>,
    document: String,
    pub(crate) fingerprint: String,
    signature_state: SignatureState,
    signed_version_runs: bool,
    changes: Vec<DiffLine>,
    signed_at: Option<DateTime<Utc>>,
    changed_at: Option<DateTime<Utc>>,
    changed_by: Option<DeviceId>,
    changed_by_name: Option<String>,
}

pub fn build_workflow_view(
    keyring: &WorkspaceKeyring,
    listing: &WorkflowListing,
    devices: &[Device],
) -> Result<WorkflowView, UnreadableSealedText> {
    let stored_workflow = &listing.workflow;
    let opened_workflow = open_workflow(keyring, stored_workflow)?;
    let sealed_document = render_workflow_document(stored_workflow);
    let signature = stored_workflow.signature.as_ref();
    let state = read_signature_state(stored_workflow, devices);
    let signed_version_runs =
        does_signed_version_run(stored_workflow, devices);

    let mut changes = Vec::new();
    if let Some(signature) = signature
        && state != SignatureState::Signed
    {
        let signed_text = if signed_version_runs {
            open_sealed_document(keyring, &signature.signed_document)?
        } else {
            String::new()
        };
        let current_text = open_sealed_document(keyring, &sealed_document)?;
        changes = diff_lines(&signed_text, &current_text);
    }
    let agent_names = agents_in_order(&opened_workflow)
        .iter()
        .map(|agent| agent.name.clone())
        .collect();

    let changed_by_name = listing.changed_by.as_ref().and_then(|changer| {
        devices
            .iter()
            .find(|device| &device.id == changer)
            .map(|device| device.name.clone())
    });

    Ok(WorkflowView {
        document: render_workflow_document(&opened_workflow),
        fingerprint: fingerprint_workflow(stored_workflow),
        workflow: opened_workflow,
        agent_names,
        signature_state: state,
        signed_version_runs,
        changes,
        signed_at: listing.signed_at,
        changed_at: listing.changed_at,
        changed_by: listing.changed_by.clone(),
        changed_by_name,
    })
}

pub async fn show_workflow(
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

pub fn fingerprint_workflow(sealed_workflow: &Workflow) -> String {
    let sealed_document = render_workflow_document(sealed_workflow);
    fingerprint_shown_content(&[sealed_document.as_bytes()])
}

pub async fn read_stored_workflow(
    client: &SignedServerClient<'_>,
    workflow_id: WorkflowId,
) -> Result<WorkflowListing, NodeError> {
    let listings = client.list_workflows().await?;
    let found_workflow = listings
        .into_iter()
        .find(|listing| listing.workflow.id == workflow_id);
    found_workflow.ok_or_else(|| NodeError::NotFound {
        kind: "workflow",
        identifier: workflow_id.0.to_string(),
    })
}

pub fn read_signature_state(
    stored_workflow: &Workflow,
    devices: &[Device],
) -> SignatureState {
    let signature = stored_workflow.signature.as_ref();
    read_document_state(
        &WorkflowDocument::from(stored_workflow),
        signature,
        find_signer_key(signature, devices),
    )
}

fn does_signed_version_run(
    stored_workflow: &Workflow,
    devices: &[Device],
) -> bool {
    let signature = stored_workflow.signature.as_ref();
    signature.is_some_and(|signed| {
        let document = WorkflowDocument {
            text: signed.signed_document.clone(),
            ..WorkflowDocument::from(stored_workflow)
        };
        let signer_key = find_signer_key(signature, devices);
        read_document_state(&document, signature, signer_key)
            == SignatureState::Signed
    })
}

fn find_signer_key<'devices>(
    signature: Option<&WorkflowSignature>,
    devices: &'devices [Device],
) -> Option<&'devices [u8]> {
    let signer = find_signer(devices, &signature?.signed_by)?;
    Some(signer.signing_public_key.as_slice())
}

fn find_signer<'devices>(
    devices: &'devices [Device],
    signer_id: &DeviceId,
) -> Option<&'devices Device> {
    devices
        .iter()
        .find(|device| &device.id == signer_id && !device.revoked)
}
