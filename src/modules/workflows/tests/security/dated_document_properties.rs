use agon_modules::workflows::{
    SignatureState, WorkflowDocument, WorkflowSignature, read_document_state,
    sign_workflow,
};
use agon_shared::encryption::ItemProof;
use agon_shared::ids::WorkflowId;
use chrono::TimeDelta;
use proptest::prelude::*;
use uuid::Uuid;

use crate::support::encryption::secret_strategies::{
    distinct_secrets_strategy, flip_bit, secret_strategy,
};
use crate::support::encryption::signer_support::open_signer;
use crate::support::entity_strategies::{sample_time, sample_workflow};
use crate::support::property_failure::fail;

#[derive(Clone, Copy, Debug)]
enum ProofChange {
    Signature,
    Time,
    Workflow,
    Signer,
}

fn any_proof_change() -> impl Strategy<Value = ProofChange> {
    prop_oneof![
        Just(ProofChange::Signature),
        Just(ProofChange::Time),
        Just(ProofChange::Workflow),
        Just(ProofChange::Signer),
    ]
}

fn read_proof(
    signature: &WorkflowSignature,
) -> Result<ItemProof, TestCaseError> {
    signature.proof.clone().ok_or_else(|| fail("no proof"))
}

proptest! {
    #[test]
    fn test_read_document_state_property_only_a_dated_signature_counts(
        secret in secret_strategy(),
        agent_tasks in prop::collection::vec("[a-z ]{1,12}", 1..4),
        is_dated in any::<bool>(),
    ) {
        let signer = open_signer(&secret)?;
        let mut workflow = sample_workflow(&agent_tasks);
        let signature =
            sign_workflow(&signer.identity, &workflow, sample_time())
                .map_err(fail)?;
        workflow.signature = Some(WorkflowSignature {
            proof: signature.proof.clone().filter(|_| is_dated),
            ..signature
        });

        let state = read_document_state(
            &WorkflowDocument::from(&workflow),
            workflow.signature.as_ref(),
            Some(&signer.signer_key),
        );

        let expected = if is_dated {
            SignatureState::Signed
        } else {
            SignatureState::NotSignedYet
        };
        prop_assert_eq!(state, expected);
    }

    #[test]
    fn test_read_document_state_property_a_changed_proof_is_never_signed(
        (secret, other_secret) in distinct_secrets_strategy(),
        agent_tasks in prop::collection::vec("[a-z ]{1,12}", 1..4),
        change in any_proof_change(),
        position in any::<usize>(),
        bit in any::<u8>(),
        seconds in 1_i64..100_000,
    ) {
        let signer = open_signer(&secret)?;
        let other = open_signer(&other_secret)?;
        let mut workflow = sample_workflow(&agent_tasks);
        let signature =
            sign_workflow(&signer.identity, &workflow, sample_time())
                .map_err(fail)?;
        let proof = read_proof(&signature)?;
        let changed = match change {
            ProofChange::Signature => ItemProof {
                signature: flip_bit(&proof.signature, position, bit),
                ..proof
            },
            ProofChange::Time => ItemProof {
                signed_at: proof.signed_at + TimeDelta::seconds(seconds),
                ..proof
            },
            ProofChange::Workflow => {
                workflow.id = WorkflowId(Uuid::from_u128(404));
                proof
            }
            ProofChange::Signer => read_proof(
                &sign_workflow(&other.identity, &workflow, sample_time())
                    .map_err(fail)?,
            )?,
        };
        workflow.signature = Some(WorkflowSignature {
            proof: Some(changed),
            ..signature
        });

        let state = read_document_state(
            &WorkflowDocument::from(&workflow),
            workflow.signature.as_ref(),
            Some(&signer.signer_key),
        );

        prop_assert_eq!(state, SignatureState::ChangedNotSigned);
    }
}
