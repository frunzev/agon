use agon_shared::encryption::{
    DeviceIdentity, SecurityError, device_id_for, encode_canonical_message,
    verify_signature,
};
use agon_shared::ids::{ApprovalId, DeviceId, RunId};
use chrono::{DateTime, Utc};
use orchestration_core::approval::{
    ApprovalAction, ApprovalDecision, ApprovalRequest, SignedDecision,
};
use serde::Serialize;
use sha2::{Digest, Sha256};

const DECISION_DOMAIN: &str = "orchestration-approval-decision-v1";

#[derive(Serialize)]
struct RequestStatement<'statement> {
    request_id: &'statement ApprovalId,
    run_id: &'statement Option<RunId>,
    action: &'statement ApprovalAction,
    requested_by: &'statement DeviceId,
    requested_at: &'statement DateTime<Utc>,
}

#[derive(Serialize)]
struct DecisionStatement<'statement> {
    #[serde(flatten)]
    request: RequestStatement<'statement>,
    decision: ApprovalDecision,
    decided_by: &'statement DeviceId,
    decided_at: &'statement DateTime<Utc>,
}

pub fn fingerprint_request(
    request: &ApprovalRequest,
) -> Result<String, SecurityError> {
    let statement_json = serde_json::to_vec(&describe_request(request))?;
    Ok(hex::encode(Sha256::digest(statement_json)))
}

pub fn sign_decision(
    identity: &DeviceIdentity,
    request: &ApprovalRequest,
    decision: ApprovalDecision,
    decided_at: DateTime<Utc>,
) -> Result<SignedDecision, SecurityError> {
    let decided_by = identity.device_id();
    let message =
        encode_decision_message(request, decision, &decided_by, &decided_at)?;

    Ok(SignedDecision {
        decision,
        signature: identity.sign(&message),
        decided_by,
        decided_at,
    })
}

pub fn verify_decision(
    request: &ApprovalRequest,
    signed_decision: &SignedDecision,
    signer_key: &[u8],
) -> Result<(), SecurityError> {
    if device_id_for(signer_key) != signed_decision.decided_by {
        return Err(SecurityError::SignerMismatch);
    }

    let encoded_message = encode_decision_message(
        request,
        signed_decision.decision,
        &signed_decision.decided_by,
        &signed_decision.decided_at,
    );
    encoded_message.and_then(|message| {
        verify_signature(signer_key, &message, &signed_decision.signature)
    })
}

fn describe_request(request: &ApprovalRequest) -> RequestStatement<'_> {
    RequestStatement {
        request_id: &request.id,
        run_id: &request.run_id,
        action: &request.action,
        requested_by: &request.requested_by,
        requested_at: &request.requested_at,
    }
}

fn encode_decision_message(
    request: &ApprovalRequest,
    decision: ApprovalDecision,
    decided_by: &DeviceId,
    decided_at: &DateTime<Utc>,
) -> Result<Vec<u8>, SecurityError> {
    let statement = DecisionStatement {
        request: describe_request(request),
        decision,
        decided_by,
        decided_at,
    };
    let statement_json = serde_json::to_vec(&statement)?;

    Ok(encode_canonical_message(
        DECISION_DOMAIN,
        &[&statement_json],
    ))
}
