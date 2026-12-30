use agon_modules::devices::AccountView;
use agon_modules::workspaces::{
    AddWorkspaceDeviceRequest, ChangeWorkspaceKeyRequest, SealedWorkspaceKey,
};
use proptest::collection::vec;
use proptest::prelude::*;
use serde_json::Value;

use crate::account_properties::account_strategies::{
    account_view, device_identifier, sealed_workspace_key,
};
use crate::account_properties::wire_checks::{
    check_required_fields, check_round_trip, check_snake_case_keys,
};

const GENERATION_FIELD: &str = "generation";
const NEEDED_KEY_CHANGES_FIELD: &str = "workspaces_needing_new_key";
const KEY_REVISION_FIELD: &str = "key_revision";
const MAXIMUM_DEVICES: usize = 3;

fn new_key() -> impl Strategy<Value = AddWorkspaceDeviceRequest> {
    (device_identifier(), sealed_workspace_key()).prop_map(
        |(device_id, sealed_workspace_key)| AddWorkspaceDeviceRequest {
            device_id,
            sealed_workspace_key,
        },
    )
}

fn key_change() -> impl Strategy<Value = ChangeWorkspaceKeyRequest> {
    (
        any::<u64>(),
        vec(new_key(), 0..MAXIMUM_DEVICES),
        vec(device_identifier(), 0..MAXIMUM_DEVICES),
    )
        .prop_map(|(expected_generation, new_keys, left_out)| {
            ChangeWorkspaceKeyRequest {
                expected_generation,
                new_keys,
                left_out,
            }
        })
}

fn remove_field(
    encoded: &mut Value,
    field: &str,
) -> Result<(), TestCaseError> {
    let fields = encoded
        .as_object_mut()
        .ok_or_else(|| TestCaseError::fail("a message is a JSON object"))?;
    fields.remove(field);
    Ok(())
}

proptest! {
    #[test]
    fn test_change_workspace_key_request_serde_property_round_trips(
        request in key_change(),
    ) {
        check_round_trip(&request)?;
        check_snake_case_keys(&request)?;
        check_required_fields(&request, &[])?;
    }

    #[test]
    fn test_sealed_workspace_key_serde_property_an_old_one_is_the_first_key(
        sealed in sealed_workspace_key(),
    ) {
        let mut encoded = serde_json::to_value(&sealed)?;
        remove_field(&mut encoded, GENERATION_FIELD)?;

        let decoded: SealedWorkspaceKey = serde_json::from_value(encoded)?;

        let expected = SealedWorkspaceKey {
            generation: 0,
            ..sealed
        };
        prop_assert_eq!(decoded, expected);
    }

    #[test]
    fn test_account_view_serde_property_an_old_one_knows_no_key_change(
        account in account_view(),
    ) {
        let mut encoded = serde_json::to_value(&account)?;
        remove_field(&mut encoded, NEEDED_KEY_CHANGES_FIELD)?;
        remove_field(&mut encoded, KEY_REVISION_FIELD)?;

        let decoded: AccountView = serde_json::from_value(encoded)?;

        let expected = AccountView {
            workspaces_needing_new_key: Vec::new(),
            key_revision: 0,
            ..account
        };
        prop_assert_eq!(decoded, expected);
    }
}
