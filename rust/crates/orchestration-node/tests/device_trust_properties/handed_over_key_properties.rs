use orchestration_api::accounts::SealedWorkspaceKey;
use orchestration_core::identifiers::WorkspaceId;
use orchestration_node::content_sealing::{KeyRecipient, hand_over_key};
use orchestration_node::node_error::NodeError;
use orchestration_security::error::SecurityError;
use orchestration_security::identity::DeviceIdentity;
use orchestration_security::sealing::{WorkspaceKeyChain, open_sealed};
use orchestration_security::shared_workspace_keys::{
    KeyHandover, verify_key_handover,
};
use orchestration_security::workspace_memberships::verify_membership;
use proptest::prelude::*;

use crate::sealing_properties::sealing_samples::workspace_number;
use crate::support::test_device::fail;

const HANDOVER_CASES: u32 = 24;
const SEALING_KEY_LENGTH: usize = 32;

struct Handover {
    sender: DeviceIdentity,
    recipient: DeviceIdentity,
    key: WorkspaceKeyChain,
    workspace_id: WorkspaceId,
    handed: SealedWorkspaceKey,
}

fn hand_over_to_recipient(number: u128) -> Result<Handover, TestCaseError> {
    let sender = DeviceIdentity::generate().map_err(fail)?;
    let recipient = DeviceIdentity::generate().map_err(fail)?;
    let key = WorkspaceKeyChain::begin().map_err(fail)?;
    let public = recipient.public_identity();
    let workspace_id = workspace_number(number);
    let handed = hand_over_key(
        &sender,
        KeyRecipient::from(&public),
        workspace_id,
        &key,
    )
    .map_err(fail)?;
    Ok(Handover {
        sender,
        recipient,
        key,
        workspace_id,
        handed,
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(HANDOVER_CASES))]

    #[test]
    fn test_hand_over_key_property_only_the_recipient_opens_it(
        number in any::<u128>(),
    ) {
        let handover = hand_over_to_recipient(number)?;
        let stranger = DeviceIdentity::generate().map_err(fail)?;
        let sealed_key = &handover.handed.sealed_key;

        let opened =
            open_sealed(&handover.recipient, sealed_key).map_err(fail)?;

        let key_bytes = handover.key.to_bytes();
        prop_assert_eq!(handover.handed.workspace_id, handover.workspace_id);
        prop_assert_eq!(opened.as_slice(), key_bytes.as_slice());
        prop_assert!(open_sealed(&stranger, sealed_key).is_err());
        prop_assert!(open_sealed(&handover.sender, sealed_key).is_err());
    }

    #[test]
    fn test_hand_over_key_property_names_the_sender_and_the_recipient(
        number in any::<u128>(),
    ) {
        let Handover { sender, recipient, handed, .. } =
            hand_over_to_recipient(number)?;
        let stranger = DeviceIdentity::generate().map_err(fail)?;
        let public = recipient.public_identity();

        let sender_key = sender.public_identity().signing_public_key;
        let stranger_key = stranger.public_identity().sealing_public_key;
        let for_recipient = KeyHandover {
            workspace_id: handed.workspace_id,
            generation: handed.generation,
            recipient_sealing_key: &public.sealing_public_key,
            sealed_key: &handed.sealed_key,
        };
        let for_stranger = KeyHandover {
            recipient_sealing_key: &stranger_key,
            ..for_recipient
        };
        prop_assert_eq!(&handed.sender_signing_public_key, &sender_key);
        prop_assert!(verify_key_handover(
            &sender_key, &for_recipient, &handed.signature,
        ).is_ok());
        prop_assert!(verify_key_handover(
            &sender_key, &for_stranger, &handed.signature,
        ).is_err());
    }

    #[test]
    fn test_hand_over_key_property_proves_only_the_recipient_a_member(
        number in any::<u128>(),
    ) {
        let handover = hand_over_to_recipient(number)?;

        let is_member = |device: &DeviceIdentity| {
            verify_membership(
                handover.key.current(),
                handover.workspace_id,
                &device.device_id(),
                &handover.handed.membership_proof,
            )
            .is_ok()
        };
        prop_assert!(is_member(&handover.recipient));
        prop_assert!(!is_member(&handover.sender));
    }

    #[test]
    fn test_hand_over_key_property_refuses_a_malformed_recipient(
        key_length in 0_usize..=64,
    ) {
        prop_assume!(key_length != SEALING_KEY_LENGTH);
        let sender = DeviceIdentity::generate().map_err(fail)?;
        let key = WorkspaceKeyChain::begin().map_err(fail)?;
        let mut public = sender.public_identity();
        public.sealing_public_key = vec![9; key_length];

        let outcome = hand_over_key(
            &sender,
            KeyRecipient::from(&public),
            workspace_number(1),
            &key,
        );

        let is_invalid_key = matches!(
            outcome,
            Err(NodeError::Security(SecurityError::InvalidKey))
        );
        prop_assert!(is_invalid_key, "{:?}", outcome);
    }
}
