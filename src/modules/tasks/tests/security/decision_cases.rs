use agon_modules::tasks::{
    ApprovalDecision, ApprovalRequest, SignedDecision, sign_decision,
    verify_decision,
};
use agon_shared::encryption::SecurityError;
use chrono::{DateTime, Utc};
use proptest::prelude::*;

use crate::support::encryption::secret_strategies::{
    moment_strategy, secret_strategy,
};
use crate::support::encryption::signer_support::{SampleSigner, open_signer};
use crate::support::security::support::{
    approval_request_strategy, decision_strategy,
};

type DecisionCaseParts =
    (Vec<u8>, ApprovalRequest, ApprovalDecision, DateTime<Utc>);

#[derive(Clone, Debug)]
pub struct DecisionCase {
    pub secret: Vec<u8>,
    pub request: ApprovalRequest,
    pub decision: ApprovalDecision,
    pub decided_at: DateTime<Utc>,
}

#[derive(Debug)]
pub struct SignedCase {
    pub signer: SampleSigner,
    pub signed: SignedDecision,
}

fn assemble_decision_case(parts: DecisionCaseParts) -> DecisionCase {
    let (secret, request, decision, decided_at) = parts;
    DecisionCase {
        secret,
        request,
        decision,
        decided_at,
    }
}

pub fn decision_case_strategy() -> impl Strategy<Value = DecisionCase> {
    (
        secret_strategy(),
        approval_request_strategy(),
        decision_strategy(),
        moment_strategy(),
    )
        .prop_map(assemble_decision_case)
}

pub fn sign_case(case: &DecisionCase) -> Result<SignedCase, SecurityError> {
    let signer = open_signer(&case.secret)?;
    let signed_decision = sign_decision(
        &signer.identity,
        &case.request,
        case.decision,
        case.decided_at,
    )?;
    Ok(SignedCase {
        signer,
        signed: signed_decision,
    })
}

pub fn verify_case(
    case: &DecisionCase,
    signed_case: &SignedCase,
) -> Result<(), SecurityError> {
    verify_decision(
        &case.request,
        &signed_case.signed,
        &signed_case.signer.signer_key,
    )
}
