use agon_modules::devices::{
    AccountView, AppServerRecord, DeviceRegistration, HostedServerRecord,
    PairingPublicKeys, PendingJoin,
};
use agon_modules::workspaces::{
    SealedWorkspaceKey, Workspace, WorkspaceProofs,
};
use agon_shared::ids::WorkspaceId;
use agon_shared::policies::{ApprovalPolicy, ProtectedFiles};
use proptest::collection::vec;
use proptest::option;
use proptest::prelude::*;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::device::device_file_properties::device_folder::RECORD_FILE_NAMES;
use crate::support::file_reader_samples::{build_device, reader_shape};

const HOSTILE_TEXT_PATTERN: &str =
    "[\"\\\\{}\\[\\]\\x00-\\x1F\u{2028}\u{FEFF}\u{1F600} a-z]{1,24}";
const LONGEST_UNRELATED_CONTENT: usize = 64;
const LONGEST_BYTES: usize = 48;
const MOST_WORKSPACES: usize = 3;
const MOST_WORDS: usize = 5;
const LONGEST_LONG_TEXT: usize = 4096;

pub fn hostile_text_strategy() -> BoxedStrategy<String> {
    prop_oneof![
        Just(String::new()),
        any::<String>(),
        HOSTILE_TEXT_PATTERN,
        vec(any::<char>(), LONGEST_LONG_TEXT)
            .prop_map(|characters| characters.into_iter().collect()),
    ]
    .boxed()
}

fn bytes_strategy() -> impl Strategy<Value = Vec<u8>> {
    vec(any::<u8>(), 0..LONGEST_BYTES)
}

fn registration_strategy() -> impl Strategy<Value = DeviceRegistration> {
    (reader_shape(), 1_u8..=u8::MAX, hostile_text_strategy()).prop_filter_map(
        "the device is built",
        |(shape, seed, name)| {
            let device = build_device(shape, seed).ok()?;
            Some(DeviceRegistration {
                name,
                role: device.role,
                kind: device.kind,
                key_kind: device.key_kind,
                signing_public_key: device.signing_public_key,
                sealing_public_key: device.sealing_public_key,
                machine_fingerprint: device.machine_fingerprint,
                peer_address: device.peer_address,
            })
        },
    )
}

pub fn pending_join_strategy() -> impl Strategy<Value = PendingJoin> {
    (
        any::<u128>(),
        hostile_text_strategy(),
        bytes_strategy(),
        (bytes_strategy(), bytes_strategy()),
        (
            bytes_strategy(),
            vec(hostile_text_strategy(), 0..MOST_WORDS),
            option::of(registration_strategy()),
        ),
    )
        .prop_map(
            |(number, display_code, nonce, (signing, sealing), agreed)| {
                let (approver_commitment, confirmed_words, asked_device) =
                    agreed;
                PendingJoin {
                    join_id: Uuid::from_u128(number),
                    display_code,
                    joiner_nonce: nonce,
                    approver: PairingPublicKeys {
                        signing_public_key: signing,
                        sealing_public_key: sealing,
                    },
                    approver_commitment,
                    confirmed_words,
                    asked_device,
                }
            },
        )
}

pub fn app_server_strategy() -> impl Strategy<Value = AppServerRecord> {
    hostile_text_strategy()
        .prop_map(|server_address| AppServerRecord { server_address })
}

pub fn hosted_server_strategy() -> impl Strategy<Value = HostedServerRecord> {
    any::<u16>().prop_map(|port| HostedServerRecord { port })
}

fn workspace_strategy() -> impl Strategy<Value = Workspace> {
    (
        any::<u128>(),
        hostile_text_strategy(),
        hostile_text_strategy(),
    )
        .prop_map(|(number, name, app_server_address)| Workspace {
            id: WorkspaceId(Uuid::from_u128(number)),
            name,
            app_server_address,
            approval_policy: ApprovalPolicy::default(),
            protected_files: ProtectedFiles::default(),
            proofs: WorkspaceProofs::default(),
        })
}

fn sealed_key_strategy() -> impl Strategy<Value = SealedWorkspaceKey> {
    (
        (any::<u128>(), any::<u64>()),
        bytes_strategy(),
        bytes_strategy(),
        bytes_strategy(),
        bytes_strategy(),
    )
        .prop_map(
            |(numbers, sealed_key, sender, signature, membership_proof)| {
                let (number, generation) = numbers;
                SealedWorkspaceKey {
                    workspace_id: WorkspaceId(Uuid::from_u128(number)),
                    generation,
                    sealed_key,
                    sender_signing_public_key: sender,
                    signature,
                    membership_proof,
                }
            },
        )
}

fn list_ids(workspaces: &[Workspace]) -> Vec<WorkspaceId> {
    workspaces.iter().map(|workspace| workspace.id).collect()
}

pub fn account_strategy() -> impl Strategy<Value = AccountView> {
    (
        reader_shape(),
        1_u8..=u8::MAX,
        vec(workspace_strategy(), 0..MOST_WORKSPACES),
        vec(sealed_key_strategy(), 0..MOST_WORKSPACES),
        any::<u64>(),
    )
        .prop_filter_map(
            "the device is built",
            |(
                shape,
                seed,
                workspaces,
                sealed_workspace_keys,
                key_revision,
            )| {
                let device = build_device(shape, seed).ok()?;
                Some(AccountView {
                    device,
                    workspaces_needing_new_key: list_ids(&workspaces),
                    workspaces,
                    sealed_workspace_keys,
                    key_revision,
                })
            },
        )
}

pub fn unrelated_name_strategy() -> impl Strategy<Value = &'static str> {
    prop::sample::select(RECORD_FILE_NAMES.to_vec())
}

pub fn unrelated_content_strategy() -> impl Strategy<Value = Vec<u8>> {
    vec(any::<u8>(), 0..LONGEST_UNRELATED_CONTENT)
}

pub fn wrong_shape_strategy() -> impl Strategy<Value = Value> {
    prop_oneof![
        Just(Value::Null),
        any::<i64>().prop_map(|number| json!(number)),
        any::<String>().prop_map(|text| json!(text)),
        any::<bool>().prop_map(|flag| json!(flag)),
        Just(json!([])),
        Just(json!({})),
    ]
}
