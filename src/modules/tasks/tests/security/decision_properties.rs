use agon_modules::tasks::{ApprovalDecision, sign_decision, verify_decision};
use agon_shared::encryption::{DeviceIdentity, SecurityError};
use chrono::TimeDelta;
use proptest::prelude::*;

use crate::security::decision_cases::{
    decision_case_strategy, sign_case, verify_case,
};
use crate::support::encryption::secret_strategies::{
    distinct_secrets_strategy, flip_bit, moment_strategy,
};
use crate::support::security::support::{
    approval_request_strategy, decision_strategy,
};

fn opposite_decision(decision: ApprovalDecision) -> ApprovalDecision {
    match decision {
        ApprovalDecision::Approved => ApprovalDecision::Denied,
        ApprovalDecision::Denied => ApprovalDecision::Approved,
    }
}

proptest! {
    #[test]
    fn test_sign_decision_property_verifies_with_signer_key(
        case in decision_case_strategy(),
    ) {
        let signed_case = sign_case(&case)?;
        let signer_identity = &signed_case.signer.identity;
        let signed_decision = &signed_case.signed;

        prop_assert_eq!(signed_decision.decision, case.decision);
        let signer_id = signer_identity.device_id();
        prop_assert_eq!(&signed_decision.decided_by, &signer_id);
        prop_assert_eq!(signed_decision.decided_at, case.decided_at);
        prop_assert_eq!(verify_case(&case, &signed_case), Ok(()));
    }

    #[test]
    fn test_verify_decision_property_ignores_decision_stored_on_request(
        case in decision_case_strategy(),
    ) {
        let signed_case = sign_case(&case)?;
        let signed = &signed_case.signed;
        let mut decided_request = case.request.clone();
        decided_request.decision = Some(signed.clone());

        let signer_key = &signed_case.signer.signer_key;
        let verification =
            verify_decision(&decided_request, signed, signer_key);

        prop_assert_eq!(verification, Ok(()));
    }

    #[test]
    fn test_verify_decision_property_any_flipped_signature_bit_fails(
        case in decision_case_strategy(),
        position in any::<usize>(),
        bit in any::<u8>(),
    ) {
        let mut signed_case = sign_case(&case)?;
        let signature = &signed_case.signed.signature;
        signed_case.signed.signature = flip_bit(signature, position, bit);

        let verification = verify_case(&case, &signed_case);

        prop_assert_eq!(verification, Err(SecurityError::InvalidSignature));
    }

    #[test]
    fn test_verify_decision_property_changed_decision_fails(
        case in decision_case_strategy(),
    ) {
        let mut signed_case = sign_case(&case)?;
        signed_case.signed.decision = opposite_decision(case.decision);

        let verification = verify_case(&case, &signed_case);

        prop_assert_eq!(verification, Err(SecurityError::InvalidSignature));
    }

    #[test]
    fn test_verify_decision_property_changed_decision_time_fails(
        case in decision_case_strategy(),
        shift_nanoseconds in 1_i64..i64::from(u32::MAX),
    ) {
        let mut signed_case = sign_case(&case)?;
        let shift = TimeDelta::nanoseconds(shift_nanoseconds);
        signed_case.signed.decided_at = case.decided_at + shift;

        let verification = verify_case(&case, &signed_case);

        prop_assert_eq!(verification, Err(SecurityError::InvalidSignature));
    }

    #[test]
    fn test_verify_decision_property_other_request_fails(
        case in decision_case_strategy(),
        other_request in approval_request_strategy(),
    ) {
        prop_assume!(case.request != other_request);
        let signed_case = sign_case(&case)?;

        let signer_key = &signed_case.signer.signer_key;
        let verification =
            verify_decision(&other_request, &signed_case.signed, signer_key);

        prop_assert_eq!(verification, Err(SecurityError::InvalidSignature));
    }

    #[test]
    fn test_verify_decision_property_other_signer_key_fails(
        (signer_secret, other_secret) in distinct_secrets_strategy(),
        request in approval_request_strategy(),
        decision in decision_strategy(),
        decided_at in moment_strategy(),
    ) {
        let signer = DeviceIdentity::from_secret_bytes(&signer_secret)?;
        let other = DeviceIdentity::from_secret_bytes(&other_secret)?;
        let other_key = other.public_identity().signing_public_key;
        let signed = sign_decision(&signer, &request, decision, decided_at)?;

        let verification = verify_decision(&request, &signed, &other_key);

        prop_assert_eq!(verification, Err(SecurityError::SignerMismatch));
    }
}
