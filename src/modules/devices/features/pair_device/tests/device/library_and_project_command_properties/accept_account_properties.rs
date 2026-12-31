use proptest::prelude::*;
use serde_json::{Value, json};

use crate::pair_device::device::approver_pairing_properties::desk_cases::check_joined_pairings;
use crate::support::approver_pairing_properties::approver_desk::{
    APPROVED_STATE, ApproverDesk, JoinedPairing, read_approver_words,
};
use crate::support::join_finishing::finish_join;
use crate::support::json_text::read_text;
use crate::support::library_and_project_command_properties::library_desk::{
    everywhere_scope, without_proofs,
};
use crate::support::property_failure::fail;
use crate::support::test_device::TestDevice;

const JOIN_CASES: u32 = 2;
const SHARED_RULE_TITLE: &str = "Shared between devices";

fn read_device_id(device: &TestDevice) -> Result<Value, String> {
    let status = device.run(&json!({ "command": "status" }))?;
    Ok(status["device_id"].clone())
}

fn finish_approved_join(
    desk: &ApproverDesk,
    joined: &JoinedPairing,
) -> Result<Value, TestCaseError> {
    read_approver_words(&desk.approver, &joined.code).map_err(fail)?;
    desk.approve(&desk.approver, &joined.code).map_err(fail)?;
    finish_join(&|command| joined.joiner.run(command)).map_err(fail)
}

#[test]
fn test_accept_account_property_the_account_belongs_to_the_joiner() {
    check_joined_pairings(JOIN_CASES, &Just(()), |desk, joined, ()| {
        let approved = finish_approved_join(desk, joined)?;
        let status = joined.joiner.run(&json!({ "command": "status" }));

        let status = status.map_err(fail)?;
        let own_device_id = read_device_id(&joined.joiner).map_err(fail)?;
        prop_assert_eq!(&approved["device"]["id"], &own_device_id);
        prop_assert_eq!(&status["account"]["device"], &approved["device"]);
        Ok(())
    });
}

#[test]
fn test_accept_account_property_the_approved_workspace_keys_open() {
    check_joined_pairings(
        JOIN_CASES,
        &"[a-z ]{1,20}",
        |desk, joined, details| {
            let approved = finish_approved_join(desk, joined)?;
            let workspace_id =
                read_text(&approved, "/workspaces/0/id").map_err(fail)?;
            let joiner_rule = joined.joiner.run(&json!({
                "command": "create_rule",
                "workspace_id": workspace_id,
                "title": SHARED_RULE_TITLE,
                "details": details,
                "scope": everywhere_scope(),
            }));
            let approver_rules = desk.approver.run(&json!({
                "command": "list_rules",
                "workspace_id": workspace_id,
            }));

            let joiner_rule = without_proofs(joiner_rule.map_err(fail)?);
            let approver_rules = approver_rules.map_err(fail)?;
            let listed = without_proofs(approver_rules);
            let listed = listed.as_array().cloned().unwrap_or_default();
            prop_assert!(listed.contains(&joiner_rule), "{:?}", listed);
            Ok(())
        },
    );
}

#[test]
fn test_accept_account_property_unshared_workspaces_stay_closed() {
    check_joined_pairings(JOIN_CASES, &Just(()), |desk, joined, ()| {
        read_approver_words(&desk.approver, &joined.code).map_err(fail)?;
        desk.approver
            .run(&json!({
                "command": "approve_pairing",
                "code": joined.code,
                "workspace_ids": [],
            }))
            .map_err(fail)?;
        let approved = finish_join(&|command| joined.joiner.run(command))
            .map_err(fail)?;
        let refused = joined.joiner.run(&json!({
            "command": "create_rule",
            "workspace_id": desk.account["workspaces"][0]["id"],
            "title": SHARED_RULE_TITLE,
            "details": "",
            "scope": everywhere_scope(),
        }));

        prop_assert_eq!(&approved["state"], &json!(APPROVED_STATE));
        prop_assert_eq!(&approved["workspaces"], &json!([]));
        prop_assert!(refused.is_err(), "{:?}", refused);
        Ok(())
    });
}
