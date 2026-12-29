use std::slice::from_ref;
use std::sync::Arc;

use agon_modules::workspaces::{
    SealedWorkspaceKey, WorkspaceKeyring, keep_proven_workspaces,
};
use agon_shared::encryption::{
    DeviceIdentity, IDENTITY_SECRET_LENGTH, encode_canonical_message,
    verify_signature,
};
use agon_shared::ids::WorkspaceId;
use proptest::prelude::*;
use uuid::Uuid;

use super::joined_device::Joined;
use crate::made_up_device::{describe_device, fail};

const FIRST_KEY_DOMAIN: &str = "agents-orchestration/workspace-key-handover/1";
const LATER_KEY_DOMAIN: &str = "agents-orchestration/workspace-key-handover/2";
const WORKSPACE_NUMBER: u128 = 0x0011_2233_4455_6677_8899_aabb_ccdd_eeff;
const KEY_LENGTH: usize = 32;
const SENDER_SECRET: [u8; IDENTITY_SECRET_LENGTH] =
    [11; IDENTITY_SECRET_LENGTH];
const RECIPIENT_SECRET: [u8; IDENTITY_SECRET_LENGTH] =
    [22; IDENTITY_SECRET_LENGTH];
const SENDER_SIGNING_KEY: &str =
    "66be7e332c7a453332bd9d0a7f7db055f5c5ef1a06ada66d98b39fb6810c473a";

struct RecordedHandover {
    key_bytes: &'static [u8],
    sealed_key: &'static str,
    signature: &'static str,
    membership_proof: &'static str,
}

const RECORDED_FIRST_KEY: RecordedHandover = RecordedHandover {
    key_bytes: &[33],
    sealed_key: "\
        a90243f5635d9de74bdeb9f61b023affc257912e61f6cd0307ff3fab98692c3d\
        e31f1eaddb6fb93d8e9e0355cb84c76fb9d36b7e8e4738c3b94e4234df2bad1c\
        40dd77fd3a792dd50a448ef2fee3ca46",
    signature: "\
        1b725137086fa3cb8d80f09614c0ac3c3d3c56591bc10bc5065a5fdfc1d20f57\
        ea1ef1dd047dbd5756ef9aee8102cf7d99bf5aecd048a5338019d32ed052d00f",
    membership_proof: "\
        48f921f57b805b74b387163afa69a171c6ddb33db3be6dd9bc8b873a2c803f67\
        78a08b538142a6a4cf592c268c4600117113f7c4f9c6a9be59907a7d197265e6\
        957366bb811ab682dcf691b85f0a3df89947081c31aedaf336493c78cf2db520\
        a236c4852567c6643c25bf91bda37a632cdd5c9ad65f1b5e7e5dee7cd66fa29c\
        9f12d479a6171011232ea9e51a7e25316a82dd03c66d5081409325",
};

const RECORDED_LATER_KEY: RecordedHandover = RecordedHandover {
    key_bytes: &[55, 44, 33],
    sealed_key: "\
        ff31ce94fc8c9c219efcaf5c0a6e9a7f93854bceda2d11165263bfd84d28ce07\
        3d9d0ccdc443edd1a22c2c86bb97807e7f96a8fb7103634c1da4818c7c12643c\
        28f58ae13e9d54aeaa032e284126cc668c842d3a133e7d18d7602ac3028dc84b\
        580d0119065aaa7097230a78cacf1dc8d316ae803124c33eaece580b095c2146\
        a2344fa6a53e88d0bb4d4535aa2ec64e",
    signature: "\
        30b0c6e0f46dd363cdc2decc9787d3dc08a55c9472c4d5321ca5eac74e96661b\
        da5a7d1b50934961fa10d92fb4387a45a7172e67241f021cf5499fcd5c697005",
    membership_proof: "\
        bbc44e63ed931f04727d337ce401473aebb21204c5865b796efadb8967fe9489\
        2ee9ff307ddd6798321f7b9fac8c6963e473e7357f8d98b6c1f5b3d1df533c2e\
        062ca9c257fc6616e313b486179a882f0d47fa7da84bee4d750cc687887e4edf\
        4cd43174a27bd6adabfd8477c60f9292be7feffda96fdccfaeae9b225cf714a7\
        ad5d6746b985bacafa98183d33c99d05f1d17a5d9d818d22d3ece6",
};

fn check_recorded_handover(
    recorded: &RecordedHandover,
) -> Result<(), TestCaseError> {
    let sender =
        DeviceIdentity::from_secret_bytes(&SENDER_SECRET).map_err(fail)?;
    let recipient =
        DeviceIdentity::from_secret_bytes(&RECIPIENT_SECRET).map_err(fail)?;
    let recipient_key = recipient.public_identity().sealing_public_key;
    let workspace_id = WorkspaceId(Uuid::from_u128(WORKSPACE_NUMBER));
    let generation =
        u64::try_from(recorded.key_bytes.len() - 1).map_err(fail)?;
    let handed = SealedWorkspaceKey {
        workspace_id,
        generation,
        sender_signing_public_key: hex::decode(SENDER_SIGNING_KEY)
            .map_err(fail)?,
        sealed_key: hex::decode(recorded.sealed_key).map_err(fail)?,
        signature: hex::decode(recorded.signature).map_err(fail)?,
        membership_proof: hex::decode(recorded.membership_proof)
            .map_err(fail)?,
    };
    let message = if generation == 0 {
        encode_canonical_message(
            FIRST_KEY_DOMAIN,
            &[
                workspace_id.0.as_bytes(),
                &recipient_key,
                &handed.sealed_key,
            ],
        )
    } else {
        encode_canonical_message(
            LATER_KEY_DOMAIN,
            &[
                workspace_id.0.as_bytes(),
                &generation.to_be_bytes(),
                &recipient_key,
                &handed.sealed_key,
            ],
        )
    };

    prop_assert_eq!(&sender.sign(&message), &handed.signature);
    let sender_key = &handed.sender_signing_public_key;
    let verified = verify_signature(sender_key, &message, &handed.signature);
    prop_assert!(verified.is_ok());

    let mut joined = Joined::join()?;
    joined
        .desk
        .records()
        .trust
        .clients
        .insert(sender.device_id());
    joined.desk.identity = Arc::new(recipient);
    let accepted = joined.accept(&[], from_ref(&handed))?;
    prop_assert_eq!(&accepted.sealed_keys, from_ref(&handed));

    let recipient = &joined.desk.identity;
    let keyring =
        WorkspaceKeyring::open_sealed_keys(recipient, from_ref(&handed))
            .map_err(fail)?;
    let held = keyring.chain_for(workspace_id).map_err(fail)?;
    let expected_bytes =
        recorded.key_bytes.iter().flat_map(|key| [*key; KEY_LENGTH]);
    prop_assert!(held.to_bytes().iter().copied().eq(expected_bytes));

    let mut listed = describe_device(recipient);
    listed.workspaces.push(workspace_id);
    listed
        .workspace_proofs
        .insert(workspace_id, handed.membership_proof);
    let proven = keep_proven_workspaces(&keyring, listed);
    prop_assert_eq!(proven.workspaces, [workspace_id]);
    Ok(())
}

#[test]
fn test_accept_workspaces_a_recorded_first_key_still_counts()
-> Result<(), TestCaseError> {
    check_recorded_handover(&RECORDED_FIRST_KEY)
}

#[test]
fn test_accept_workspaces_a_recorded_later_key_still_counts()
-> Result<(), TestCaseError> {
    check_recorded_handover(&RECORDED_LATER_KEY)
}
