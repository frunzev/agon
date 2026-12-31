use agon_modules::devices::{
    CreateAccountRequest, GrantedDevice, JoinRequest,
};
use agon_modules::workspaces::WorkspaceProofs;
use proptest::prelude::*;

use crate::account_properties::account_strategies::{
    account_view, device_grant, device_registration, sealed_workspace_key,
    text,
};
use crate::account_properties::wire_checks::{
    check_required_fields, check_round_trip, check_snake_case_keys,
};

const KIND_FIELD: &str = "kind";
const MACHINE_FINGERPRINT_FIELD: &str = "machine_fingerprint";
const PEER_ADDRESS_FIELD: &str = "peer_address";
const NEWER_KEY_FIELDS: [&str; 4] = [
    "generation",
    "sender_signing_public_key",
    "signature",
    "membership_proof",
];
const WORKSPACE_PROOFS_FIELD: &str = "workspace_proofs";
const KEY_REVISION_FIELD: &str = "key_revision";
const NEEDED_KEY_CHANGES_FIELD: &str = "workspaces_needing_new_key";

fn create_account_request() -> impl Strategy<Value = CreateAccountRequest> {
    (
        (device_registration(), device_grant()),
        text(),
        sealed_workspace_key(),
        text(),
    )
        .prop_map(
            |(
                (device, grant),
                workspace_name,
                sealed_workspace_key,
                setup_code,
            )| {
                CreateAccountRequest {
                    device,
                    grant,
                    workspace_name,
                    sealed_workspace_key,
                    setup_code,
                    workspace_proofs: WorkspaceProofs::default(),
                }
            },
        )
}

fn join_request() -> impl Strategy<Value = JoinRequest> {
    (text(), device_registration())
        .prop_map(|(code, device)| JoinRequest { code, device })
}

proptest! {
    #[test]
    fn test_device_registration_serde_property_survives_json_round_trip(
        registration in device_registration(),
    ) {
        check_round_trip(&registration)?;
    }

    #[test]
    fn test_device_registration_serde_property_writes_snake_case_keys(
        registration in device_registration(),
    ) {
        check_snake_case_keys(&registration)?;
    }

    #[test]
    fn test_device_registration_serde_property_only_newer_fields_may_miss(
        registration in device_registration(),
    ) {
        check_required_fields(
            &registration,
            &[KIND_FIELD, MACHINE_FINGERPRINT_FIELD, PEER_ADDRESS_FIELD],
        )?;
    }

    #[test]
    fn test_granted_device_from_property_names_every_registered_fact(
        registration in device_registration(),
    ) {
        let expected = GrantedDevice {
            name: &registration.name,
            role: registration.role,
            kind: registration.kind,
            key_kind: registration.key_kind,
            signing_public_key: &registration.signing_public_key,
            sealing_public_key: &registration.sealing_public_key,
        };

        prop_assert_eq!(GrantedDevice::from(&registration), expected);
    }

    #[test]
    fn test_sealed_workspace_key_serde_property_survives_json_round_trip(
        sealed in sealed_workspace_key(),
    ) {
        check_round_trip(&sealed)?;
    }

    #[test]
    fn test_sealed_workspace_key_serde_property_writes_snake_case_keys(
        sealed in sealed_workspace_key(),
    ) {
        check_snake_case_keys(&sealed)?;
    }

    #[test]
    fn test_sealed_workspace_key_serde_property_only_newer_fields_may_miss(
        sealed in sealed_workspace_key(),
    ) {
        check_required_fields(&sealed, &NEWER_KEY_FIELDS)?;
    }

    #[test]
    fn test_create_account_request_serde_property_survives_json_round_trip(
        request in create_account_request(),
    ) {
        check_round_trip(&request)?;
    }

    #[test]
    fn test_create_account_request_serde_property_writes_snake_case_keys(
        request in create_account_request(),
    ) {
        check_snake_case_keys(&request)?;
    }

    #[test]
    fn test_create_account_request_serde_property_only_proofs_may_miss(
        request in create_account_request(),
    ) {
        check_required_fields(&request, &[WORKSPACE_PROOFS_FIELD])?;
    }

    #[test]
    fn test_account_view_serde_property_survives_json_round_trip(
        account in account_view(),
    ) {
        check_round_trip(&account)?;
    }

    #[test]
    fn test_account_view_serde_property_writes_snake_case_keys(
        account in account_view(),
    ) {
        check_snake_case_keys(&account)?;
    }

    #[test]
    fn test_account_view_serde_property_only_key_changes_may_miss(
        account in account_view(),
    ) {
        let optional_fields = [NEEDED_KEY_CHANGES_FIELD, KEY_REVISION_FIELD];
        check_required_fields(&account, &optional_fields)?;
    }

    #[test]
    fn test_join_request_serde_property_survives_json_round_trip(
        request in join_request(),
    ) {
        check_round_trip(&request)?;
    }

    #[test]
    fn test_join_request_serde_property_writes_snake_case_keys(
        request in join_request(),
    ) {
        check_snake_case_keys(&request)?;
    }

    #[test]
    fn test_join_request_serde_property_needs_every_field(
        request in join_request(),
    ) {
        check_required_fields(&request, &[])?;
    }
}
