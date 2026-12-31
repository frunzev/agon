use agon_shared::encryption::{
    DeviceIdentity, ItemProof, SecurityError, SignedItem, device_id_for,
    encode_canonical_message, prove_item, verify_item, verify_signature,
};
use agon_shared::ids::WorkflowId;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::workflow::{SignatureState, Workflow, WorkflowSignature};
use super::workflow_document::render_workflow_document;

const DOCUMENT_DOMAIN: &str = "orchestration-workflow-document-v1";

#[derive(Clone, Debug)]
pub struct WorkflowDocument {
    pub workflow_id: WorkflowId,
    pub text: String,
    pub proof: Option<ItemProof>,
}

impl From<&Workflow> for WorkflowDocument {
    fn from(workflow: &Workflow) -> Self {
        let signature = workflow.signature.as_ref();
        Self {
            workflow_id: workflow.id,
            text: render_workflow_document(workflow),
            proof: signature.and_then(|signature| signature.proof.clone()),
        }
    }
}

impl SignedItem for WorkflowDocument {
    type Statement = String;

    const DOMAIN: &'static str = "orchestration-workflow-v1";

    fn id(&self) -> Uuid {
        self.workflow_id.0
    }

    fn statement(&self) -> String {
        self.text.clone()
    }

    fn proof(&self) -> Option<&ItemProof> {
        self.proof.as_ref()
    }
}

pub fn sign_workflow(
    identity: &DeviceIdentity,
    workflow: &Workflow,
    now: DateTime<Utc>,
) -> Result<WorkflowSignature, SecurityError> {
    let document = WorkflowDocument::from(workflow);
    Ok(WorkflowSignature {
        proof: Some(prove_item(identity, &document, now)?),
        ..sign_document(identity, &document.text)
    })
}

#[must_use]
pub fn read_document_state(
    document: &WorkflowDocument,
    signature: Option<&WorkflowSignature>,
    signer_key: Option<&[u8]>,
) -> SignatureState {
    let state = signature_state(signature, &document.text, signer_key);
    let (SignatureState::Signed, Some(signer_key)) = (state, signer_key)
    else {
        return state;
    };
    let Some(proof) = &document.proof else {
        return SignatureState::NotSignedYet;
    };
    match verify_item(document, proof, signer_key) {
        Ok(()) => SignatureState::Signed,
        Err(_) => SignatureState::ChangedNotSigned,
    }
}

#[must_use]
pub fn sign_document(
    identity: &DeviceIdentity,
    document: &str,
) -> WorkflowSignature {
    let message = encode_document(document);

    WorkflowSignature {
        signed_by: identity.device_id(),
        signature: identity.sign(&message),
        signed_document: document.to_owned(),
        proof: None,
    }
}

#[must_use]
pub fn signature_state(
    signature: Option<&WorkflowSignature>,
    current_document: &str,
    signer_key: Option<&[u8]>,
) -> SignatureState {
    let Some(signature) = signature else {
        return SignatureState::NotSignedYet;
    };
    let Some(signer_key) = signer_key else {
        return SignatureState::ChangedNotSigned;
    };
    if signature.signed_document != current_document {
        return SignatureState::ChangedNotSigned;
    }
    if device_id_for(signer_key) != signature.signed_by {
        return SignatureState::ChangedNotSigned;
    }

    let message = encode_document(current_document);
    match verify_signature(signer_key, &message, &signature.signature) {
        Ok(()) => SignatureState::Signed,
        Err(_) => SignatureState::ChangedNotSigned,
    }
}

fn encode_document(document: &str) -> Vec<u8> {
    encode_canonical_message(DOCUMENT_DOMAIN, &[document.as_bytes()])
}
