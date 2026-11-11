use orchestration_core::workflow::{SignatureState, Workflow};
use orchestration_core::workflow_document::render_workflow_document;
use orchestration_security::documents::signature_state;

use crate::device_registration::signing_key_of;
use crate::stored_state::StoredState;

#[must_use]
pub fn read_signature_state(
    state: &StoredState,
    workflow: &Workflow,
) -> SignatureState {
    let signature = workflow.signature.as_ref();
    let signer_key = signature
        .and_then(|signature| signing_key_of(state, &signature.signed_by));
    signature_state(
        signature,
        &render_workflow_document(workflow),
        signer_key.as_deref(),
    )
}
