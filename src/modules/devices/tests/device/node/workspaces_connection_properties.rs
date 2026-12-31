use agon_modules::devices::{
    AccountView, Device, NodeError, describe_account, put_workspaces_into,
};
use agon_modules::workspaces::{
    DeviceProblem, KeySafe, SealedWorkspaceKey, Workspace,
    WorkspaceKeyProblem, WorkspaceProofs,
};
use agon_shared::encryption::SecurityError;
use agon_shared::ids::{DeviceId, WorkspaceId};
use agon_shared::names::NameProblem;
use agon_shared::policies::{ApprovalPolicy, ProtectedFiles};
use proptest::collection::{btree_map, vec};
use proptest::prelude::*;
use proptest::sample::select;
use serde::de::Error as _;
use tempfile::TempDir;
use uuid::Uuid;

use crate::support::file_reader_samples::{build_device, reader_shape};
use crate::support::node_access_properties::access_node::open_node;
use crate::support::property_failure::fail;

const CHANGED_MEANWHILE_STATUS: u16 = 409;
const UNREAD_KEY_STATUS: u16 = 428;
const LONGEST_BYTES: usize = 48;
const MOST_ENTRIES: usize = 4;
const SAVING_CASES: u32 = 16;

fn status_strategy() -> impl Strategy<Value = u16> {
    prop_oneof![
        Just(CHANGED_MEANWHILE_STATUS),
        Just(UNREAD_KEY_STATUS),
        any::<u16>(),
    ]
}

fn key_problem_strategy() -> impl Strategy<Value = WorkspaceKeyProblem> {
    select(vec![
        WorkspaceKeyProblem::Outdated,
        WorkspaceKeyProblem::NotReplaced,
    ])
}

fn node_problem_strategy() -> impl Strategy<Value = NodeError> {
    prop_oneof![
        Just(()).prop_map(|()| NodeError::NoAccount),
        Just(()).prop_map(|()| NodeError::NotLetIn),
        Just(()).prop_map(|()| NodeError::OtherDeviceData),
        any::<String>().prop_map(NodeError::ServerUnreachable),
        any::<String>().prop_map(NodeError::UnexpectedAnswer),
        (status_strategy(), any::<String>()).prop_map(|(status, message)| {
            NodeError::ServerRejected { status, message }
        }),
        key_problem_strategy().prop_map(NodeError::WorkspaceKey),
        any::<u128>().prop_map(|number| {
            NodeError::MissingWorkspaceKey(Uuid::from_u128(number))
        }),
    ]
}

fn unreadable_json(text: &str) -> serde_json::Error {
    serde_json::Error::custom(text)
}

fn module_problem_strategy() -> impl Strategy<Value = DeviceProblem> {
    prop_oneof![
        Just(SecurityError::InvalidKey).prop_map(DeviceProblem::Security),
        any::<char>().prop_map(|character| {
            DeviceProblem::Name(NameProblem::InvalidCharacter { character })
        }),
        key_problem_strategy().prop_map(DeviceProblem::WorkspaceKey),
        any::<u128>().prop_map(|number| {
            let workspace_id = WorkspaceId(Uuid::from_u128(number));
            DeviceProblem::MissingWorkspaceKey(workspace_id)
        }),
        (select(vec!["device", "workspace"]), any::<String>()).prop_map(
            |(kind, identifier)| DeviceProblem::NotFound { kind, identifier }
        ),
        (status_strategy(), any::<String>()).prop_map(|(status, message)| {
            DeviceProblem::ServerRejected { status, message }
        }),
        any::<String>().prop_map(|text| {
            DeviceProblem::UnreadableAnswer(unreadable_json(&text))
        }),
        any::<String>()
            .prop_map(|text| DeviceProblem::Json(unreadable_json(&text))),
        any::<String>().prop_map(DeviceProblem::InvalidRouteValue),
        any::<String>()
            .prop_map(|text| DeviceProblem::Elsewhere(Box::from(text))),
    ]
}

fn bytes_strategy() -> impl Strategy<Value = Vec<u8>> {
    vec(any::<u8>(), 0..LONGEST_BYTES)
}

fn workspace_id_strategy() -> impl Strategy<Value = WorkspaceId> {
    any::<u128>().prop_map(|number| WorkspaceId(Uuid::from_u128(number)))
}

fn workspace_strategy() -> impl Strategy<Value = Workspace> {
    let policies = vec![
        ApprovalPolicy::AskBeforeRiskyActions,
        ApprovalPolicy::NeverAsk,
    ];
    (
        workspace_id_strategy(),
        any::<String>(),
        any::<String>(),
        select(policies),
        vec(any::<String>(), 0..MOST_ENTRIES),
    )
        .prop_map(|(id, name, address, approval_policy, patterns)| {
            Workspace {
                id,
                name,
                app_server_address: address,
                approval_policy,
                protected_files: ProtectedFiles { patterns },
                proofs: WorkspaceProofs::default(),
            }
        })
}

fn sealed_key_strategy() -> impl Strategy<Value = SealedWorkspaceKey> {
    (
        (workspace_id_strategy(), any::<u64>()),
        bytes_strategy(),
        bytes_strategy(),
        bytes_strategy(),
        bytes_strategy(),
    )
        .prop_map(|(place, sealed_key, sender, signature, proof)| {
            let (workspace_id, generation) = place;
            SealedWorkspaceKey {
                workspace_id,
                generation,
                sealed_key,
                sender_signing_public_key: sender,
                signature,
                membership_proof: proof,
            }
        })
}

fn device_strategy() -> impl Strategy<Value = Device> {
    (
        (reader_shape(), 1_u8..=u8::MAX),
        any::<String>(),
        any::<Option<String>>(),
        any::<Option<String>>(),
        btree_map(workspace_id_strategy(), bytes_strategy(), 0..MOST_ENTRIES),
    )
        .prop_filter_map(
            "the device is built",
            |((shape, seed), name, fingerprint, approver, proofs)| {
                Some(Device {
                    name,
                    machine_fingerprint: fingerprint,
                    approved_by: approver.map(DeviceId),
                    workspaces: proofs.keys().copied().collect(),
                    workspace_proofs: proofs,
                    ..build_device(shape, seed).ok()?
                })
            },
        )
}

fn account_strategy() -> impl Strategy<Value = AccountView> {
    (
        device_strategy(),
        vec(workspace_strategy(), 0..MOST_ENTRIES),
        vec(sealed_key_strategy(), 0..MOST_ENTRIES),
        vec(workspace_id_strategy(), 0..MOST_ENTRIES),
        any::<u64>(),
    )
        .prop_map(
            |(device, workspaces, sealed_keys, needing, revision)| {
                AccountView {
                    device,
                    workspaces,
                    sealed_workspace_keys: sealed_keys,
                    workspaces_needing_new_key: needing,
                    key_revision: revision,
                }
            },
        )
}

proptest! {
    #[test]
    fn test_device_problem_property_a_node_error_comes_back_unchanged(
        problem in node_problem_strategy(),
    ) {
        let before = format!("{problem:?}: {problem}");

        let carried = DeviceProblem::from(problem);
        let carried_text = carried.to_string();
        let returned = NodeError::from(carried);

        prop_assert_eq!(carried_text, returned.to_string());
        prop_assert_eq!(format!("{returned:?}: {returned}"), before);
    }

    #[test]
    fn test_node_error_property_a_module_problem_keeps_its_text(
        problem in module_problem_strategy(),
    ) {
        let text = problem.to_string();

        prop_assert_eq!(NodeError::from(problem).to_string(), text);
    }

    #[test]
    fn test_device_problem_property_the_refusal_status_is_kept(
        status in status_strategy(),
        message in any::<String>(),
    ) {
        let refusal = NodeError::ServerRejected { status, message };

        let carried = DeviceProblem::from(refusal);

        prop_assert!(carried.is_rejected_with(status));
        let is_unread_key = status == UNREAD_KEY_STATUS;
        prop_assert_eq!(carried.needs_current_keys(), is_unread_key);
    }

    #[test]
    fn test_describe_account_property_putting_it_back_loses_nothing(
        account in account_strategy(),
    ) {
        let described = describe_account(account.clone());

        let returned = put_workspaces_into(account.device.clone(), described);

        prop_assert_eq!(returned, account);
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(SAVING_CASES))]

    #[test]
    fn test_save_workspaces_property_the_other_saved_fields_survive(
        saved in account_strategy(),
        changed in account_strategy(),
    ) {
        let data_directory = TempDir::new().map_err(fail)?;
        let node = open_node(&data_directory).map_err(fail)?;
        node.device_files().save_account(&saved).map_err(fail)?;
        let changed = describe_account(changed);

        node.save_workspaces(&changed).map_err(fail)?;

        let loaded = node.load_workspaces().map_err(fail)?;
        prop_assert_eq!(&loaded.workspaces, &changed.workspaces);
        prop_assert_eq!(&loaded.sealed_keys, &changed.sealed_keys);
        prop_assert_eq!(&loaded.needing_new_key, &changed.needing_new_key);
        prop_assert_eq!(loaded.key_revision, changed.key_revision);
        let kept = node.device_files().load_account().map_err(fail)?;
        let mut kept_device = kept.ok_or_else(|| fail("no account"))?.device;
        prop_assert_eq!(
            &kept_device.workspaces,
            &changed.device.workspaces
        );
        prop_assert_eq!(
            &kept_device.workspace_proofs,
            &changed.device.workspace_proofs
        );
        kept_device.workspaces = saved.device.workspaces.clone();
        kept_device.workspace_proofs = saved.device.workspace_proofs.clone();
        prop_assert_eq!(kept_device, saved.device);
    }
}
