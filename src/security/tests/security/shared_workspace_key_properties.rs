use orchestration_core::identifiers::{DeviceId, WorkspaceId};
use orchestration_security::error::SecurityError;
use orchestration_security::identity::DeviceIdentity;
use orchestration_security::sealing::{WorkspaceKey, seal_for};
use orchestration_security::shared_workspace_keys::{
    KeyHandover, sign_key_handover, verify_key_handover,
};
use orchestration_security::workspace_memberships::{
    prove_membership, verify_membership,
};
use proptest::prelude::*;
use uuid::Uuid;

use crate::support::{
    distinct_secrets_strategy, flip_bit, fuzz_bytes_strategy,
};

const KEY_BYTES: usize = 32;
const HANDOVER_FACT_COUNT: u8 = 5;
const FIRST_GENERATION: u64 = 0;
const FIRST_KEY_DOMAIN: &str = "agents-orchestration/workspace-key-handover/1";

#[derive(Debug)]
struct SampleHandover {
    sender: DeviceIdentity,
    recipient: DeviceIdentity,
    workspace_id: WorkspaceId,
    generation: u64,
    sealed_key: Vec<u8>,
}

fn any_workspace() -> impl Strategy<Value = WorkspaceId> {
    any::<u128>().prop_map(|number| WorkspaceId(Uuid::from_u128(number)))
}

fn any_device_id() -> impl Strategy<Value = DeviceId> {
    "[0-9a-f]{32}".prop_map(DeviceId)
}

fn any_key() -> impl Strategy<Value = WorkspaceKey> {
    any::<[u8; KEY_BYTES]>().prop_filter_map("a valid key", |key_bytes| {
        WorkspaceKey::from_bytes(&key_bytes).ok()
    })
}

fn any_generation() -> impl Strategy<Value = u64> {
    prop_oneof![Just(FIRST_GENERATION), any::<u64>()]
}

fn any_handover() -> impl Strategy<Value = SampleHandover> {
    let facts = (
        distinct_secrets_strategy(),
        any_workspace(),
        any_generation(),
        any_key(),
    );
    facts.prop_filter_map(
        "every secret makes an identity",
        |(secrets, workspace_id, generation, key)| {
            let (sender_secret, recipient_secret) = secrets;
            let recipient =
                DeviceIdentity::from_secret_bytes(&recipient_secret).ok()?;
            let sealing_key = recipient.public_identity().sealing_public_key;
            Some(SampleHandover {
                sender: DeviceIdentity::from_secret_bytes(&sender_secret)
                    .ok()?,
                sealed_key: seal_for(&sealing_key, key.to_bytes().as_ref())
                    .ok()?,
                recipient,
                workspace_id,
                generation,
            })
        },
    )
}

fn encode_like_earlier_versions(parts: &[&[u8]]) -> Vec<u8> {
    let mut message = Vec::new();
    for part in [&[FIRST_KEY_DOMAIN.as_bytes()], parts].concat() {
        message.extend_from_slice(&(part.len() as u64).to_be_bytes());
        message.extend_from_slice(part);
    }
    message
}

fn sealing_key_of(identity: &DeviceIdentity) -> Vec<u8> {
    identity.public_identity().sealing_public_key
}

proptest! {
    #[test]
    fn test_sign_key_handover_property_the_recipient_accepts_it(
        sample in any_handover(),
    ) {
        let recipient_key = sealing_key_of(&sample.recipient);
        let handover = KeyHandover {
            workspace_id: sample.workspace_id,
            generation: sample.generation,
            recipient_sealing_key: &recipient_key,
            sealed_key: &sample.sealed_key,
        };
        let sender_key = sample.sender.public_identity().signing_public_key;

        let signature = sign_key_handover(&sample.sender, &handover);

        let verified = verify_key_handover(&sender_key, &handover, &signature);
        prop_assert_eq!(verified, Ok(()));
    }

    #[test]
    fn test_verify_key_handover_property_any_changed_fact_is_refused(
        sample in any_handover(),
        (other_workspace, other_generation) in
            (any_workspace(), any_generation()),
        changed_fact in 0..HANDOVER_FACT_COUNT,
        position in any::<usize>(),
        bit in any::<u8>(),
    ) {
        prop_assume!(other_workspace != sample.workspace_id);
        prop_assume!(other_generation != sample.generation);
        let mut generation = sample.generation;
        let mut recipient_key = sealing_key_of(&sample.recipient);
        let mut sealed_key = sample.sealed_key.clone();
        let mut workspace_id = sample.workspace_id;
        let mut signature = sign_key_handover(&sample.sender, &KeyHandover {
            workspace_id,
            generation,
            recipient_sealing_key: &recipient_key,
            sealed_key: &sealed_key,
        });
        match changed_fact {
            0 => workspace_id = other_workspace,
            1 => recipient_key = flip_bit(&recipient_key, position, bit),
            2 => sealed_key = flip_bit(&sealed_key, position, bit),
            3 => generation = other_generation,
            _ => signature = flip_bit(&signature, position, bit),
        }
        let changed = KeyHandover {
            workspace_id,
            generation,
            recipient_sealing_key: &recipient_key,
            sealed_key: &sealed_key,
        };
        let sender_key = sample.sender.public_identity().signing_public_key;

        let verified = verify_key_handover(&sender_key, &changed, &signature);

        prop_assert_eq!(verified, Err(SecurityError::InvalidSignature));
    }

    #[test]
    fn test_verify_key_handover_property_an_old_signature_fits_only_a_first_key(
        sample in any_handover(),
    ) {
        let recipient_key = sealing_key_of(&sample.recipient);
        let old_signature = sample.sender.sign(&encode_like_earlier_versions(&[
            sample.workspace_id.0.as_bytes(),
            &recipient_key,
            &sample.sealed_key,
        ]));
        let handover = KeyHandover {
            workspace_id: sample.workspace_id,
            generation: sample.generation,
            recipient_sealing_key: &recipient_key,
            sealed_key: &sample.sealed_key,
        };
        let sender_key = sample.sender.public_identity().signing_public_key;

        let verified =
            verify_key_handover(&sender_key, &handover, &old_signature);

        let is_first_key = sample.generation == FIRST_GENERATION;
        prop_assert_eq!(verified.is_ok(), is_first_key);
    }

    #[test]
    fn test_verify_key_handover_property_only_the_named_sender_counts(
        sample in any_handover(),
    ) {
        let recipient_key = sealing_key_of(&sample.recipient);
        let handover = KeyHandover {
            workspace_id: sample.workspace_id,
            generation: sample.generation,
            recipient_sealing_key: &recipient_key,
            sealed_key: &sample.sealed_key,
        };
        let signature = sign_key_handover(&sample.recipient, &handover);
        let sender_key = sample.sender.public_identity().signing_public_key;

        let verified = verify_key_handover(&sender_key, &handover, &signature);

        prop_assert_eq!(verified, Err(SecurityError::InvalidSignature));
    }

    #[test]
    fn test_prove_membership_property_every_key_holder_accepts_it(
        key in any_key(),
        workspace_id in any_workspace(),
        device_id in any_device_id(),
    ) {
        let proof = prove_membership(&key, workspace_id, &device_id)?;

        let verified =
            verify_membership(&key, workspace_id, &device_id, &proof);

        prop_assert_eq!(verified, Ok(()));
    }

    #[test]
    fn test_verify_membership_property_it_fits_one_device_and_workspace(
        key in any_key(),
        (workspace_id, other_workspace) in (any_workspace(), any_workspace()),
        (device_id, other_device) in (any_device_id(), any_device_id()),
    ) {
        prop_assume!(workspace_id != other_workspace);
        prop_assume!(device_id != other_device);
        let proof = prove_membership(&key, workspace_id, &device_id)?;

        let elsewhere =
            verify_membership(&key, other_workspace, &device_id, &proof);
        let another =
            verify_membership(&key, workspace_id, &other_device, &proof);

        prop_assert!(elsewhere.is_err());
        prop_assert!(another.is_err());
    }

    #[test]
    fn test_verify_membership_property_nobody_without_the_key_can_make_one(
        key in any_key(),
        other_key in any_key(),
        workspace_id in any_workspace(),
        device_id in any_device_id(),
        invented in fuzz_bytes_strategy(),
        position in any::<usize>(),
        bit in any::<u8>(),
    ) {
        prop_assume!(key.to_bytes() != other_key.to_bytes());
        let honest = prove_membership(&key, workspace_id, &device_id)?;
        let foreign = prove_membership(&other_key, workspace_id, &device_id)?;
        let damaged = flip_bit(&honest, position, bit);

        for proof in [foreign, damaged, invented] {
            let verified =
                verify_membership(&key, workspace_id, &device_id, &proof);
            prop_assert!(verified.is_err());
        }
    }

    #[test]
    fn test_verify_membership_property_sealed_content_is_no_proof(
        key in any_key(),
        workspace_id in any_workspace(),
        device_id in any_device_id(),
    ) {
        let proof = prove_membership(&key, workspace_id, &device_id)?;
        let shown = [
            device_id.0.as_bytes().to_vec(),
            workspace_id.0.as_bytes().to_vec(),
            proof,
        ];

        for content in shown {
            let sealed = key.encrypt(&content)?;
            let verified =
                verify_membership(&key, workspace_id, &device_id, &sealed);
            prop_assert!(verified.is_err());
        }
    }
}
