use agon_modules::tasks::{ApprovalRequest, fingerprint_request};
use agon_shared::encryption::{encode_canonical_message, verify_signature};
use proptest::collection::vec;
use proptest::prelude::*;
use serde::Serialize;

use crate::security::decision_cases::{
    DecisionCase, decision_case_strategy, sign_case,
};
use crate::support::encryption::secret_strategies::short_text_strategy;
use crate::support::security::support::approval_request_strategy;

const DECISION_DOMAIN: &str = "orchestration-approval-decision-v1";

fn write_json(value: &impl Serialize) -> Result<String, TestCaseError> {
    serde_json::to_string(value)
        .map_err(|problem| TestCaseError::fail(problem.to_string()))
}

fn write_statement(case: &DecisionCase) -> Result<String, TestCaseError> {
    let signer = sign_case(case)?.signer.identity.device_id();
    let request = &case.request;
    let fields = [
        ("request_id", write_json(&request.id)?),
        ("run_id", write_json(&request.run_id)?),
        ("action", write_json(&request.action)?),
        ("requested_by", write_json(&request.requested_by)?),
        ("requested_at", write_json(&request.requested_at)?),
        ("decision", write_json(&case.decision)?),
        ("decided_by", write_json(&signer)?),
        ("decided_at", write_json(&case.decided_at)?),
    ];
    let written: Vec<String> = fields
        .iter()
        .map(|(name, value)| format!("\"{name}\":{value}"))
        .collect();
    Ok(format!("{{{}}}", written.join(",")))
}

fn list_mixtures(
    shown: &ApprovalRequest,
    other: &ApprovalRequest,
) -> [ApprovalRequest; 5] {
    let mut mixtures = [(); 5].map(|()| shown.clone());
    mixtures[0].id = other.id;
    mixtures[1].run_id = other.run_id;
    mixtures[2].action = other.action.clone();
    mixtures[3].requested_by = other.requested_by.clone();
    mixtures[4].requested_at = other.requested_at;
    mixtures
}

proptest! {
    #[test]
    fn test_sign_decision_property_signs_the_same_text_as_before(
        case in decision_case_strategy(),
    ) {
        let signed_case = sign_case(&case)?;
        let statement = write_statement(&case)?;

        let message = encode_canonical_message(
            DECISION_DOMAIN,
            &[statement.as_bytes()],
        );

        let signer_key = &signed_case.signer.signer_key;
        let signature = &signed_case.signed.signature;
        let verification = verify_signature(signer_key, &message, signature);
        prop_assert_eq!(verification, Ok(()));
    }

    #[test]
    fn test_fingerprint_request_property_any_changed_part_changes_it(
        shown in approval_request_strategy(),
        other in approval_request_strategy(),
    ) {
        let fingerprint = fingerprint_request(&shown, &[])?;

        for mixture in list_mixtures(&shown, &other) {
            let is_same = mixture == shown;
            let mixed_fingerprint = fingerprint_request(&mixture, &[])?;
            prop_assert_eq!(mixed_fingerprint == fingerprint, is_same);
        }
    }

    #[test]
    fn test_fingerprint_request_property_text_shown_beside_it_counts(
        shown in approval_request_strategy(),
        first_texts in vec(short_text_strategy(), 0..4),
        second_texts in vec(short_text_strategy(), 0..4),
    ) {
        let first: Vec<&str> =
            first_texts.iter().map(String::as_str).collect();
        let second: Vec<&str> =
            second_texts.iter().map(String::as_str).collect();

        let first_fingerprint = fingerprint_request(&shown, &first)?;
        let second_fingerprint = fingerprint_request(&shown, &second)?;

        prop_assert_eq!(
            first_fingerprint == second_fingerprint,
            first == second
        );
    }

    #[test]
    fn test_fingerprint_request_property_the_decision_does_not_change_it(
        case in decision_case_strategy(),
        is_withdrawn in any::<bool>(),
    ) {
        let mut decided = case.request.clone();
        decided.decision = Some(sign_case(&case)?.signed);
        decided.is_withdrawn = is_withdrawn;

        let fingerprint = fingerprint_request(&case.request, &[])?;

        prop_assert_eq!(fingerprint_request(&decided, &[])?, fingerprint);
    }
}
