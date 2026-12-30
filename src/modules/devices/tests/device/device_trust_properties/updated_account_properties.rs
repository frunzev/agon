use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use proptest::prelude::*;
use serde_json::{Map, Value, json};

use crate::support::command_builders::{PreparedWorkspace, prepare_workspace};
use crate::support::join_finishing::finish_join;
use crate::support::json_text::read_text;
use crate::support::node_runtime_properties::forged_workspace::list_device_views;
use crate::support::pairing_steps::join_at_address;
use crate::support::property_failure::fail;
use crate::support::test_device::TestDevice;
use crate::support::waiting::wait_for;

const UPDATE_CASES: u32 = 2;
const MOST_LOOKS: usize = 3;
const REACHING_LIMIT: Duration = Duration::from_secs(20);
const TRUSTED_DEVICES_FILE_NAME: &str = "trusted-devices.json";
const PAIR_AGAIN: &str = "pair it with the account again";
const DAMAGED_RECORD: &str = "the saved trusted devices record is damaged";
const UNOPENED_WORKSPACE_ID: &str = "6f1d2c3b-4a59-4e68-8d77-0c1b2a394857";
const DEVICE_FIELDS_SINCE_UPDATE: [&str; 2] = ["grant", "workspace_proofs"];
const KEY_FIELDS_SINCE_UPDATE: [&str; 3] =
    ["sender_signing_public_key", "signature", "membership_proof"];

struct UpdatedAccount {
    prepared: PreparedWorkspace,
    member: TestDevice,
}

fn drop_fields(record: &mut Value, fields: &[&str]) {
    if let Some(record) = record.as_object_mut() {
        for field in fields {
            record.remove(*field);
        }
    }
}

fn list_records(records: &mut Value) -> &mut Map<String, Value> {
    match records {
        Value::Object(listed) => listed,
        other => panic!("the state keeps no records: {other}"),
    }
}

fn return_to_the_earlier_state(state: &mut Value) {
    for (_, device) in list_records(&mut state["devices"]) {
        drop_fields(device, &DEVICE_FIELDS_SINCE_UPDATE);
    }
    for (_, sealed_keys) in list_records(&mut state["workspace_keys"]) {
        for sealed_key in sealed_keys.as_array_mut().into_iter().flatten() {
            drop_fields(sealed_key, &KEY_FIELDS_SINCE_UPDATE);
        }
    }
}

fn list_an_unopened_workspace(state: &mut Value) {
    return_to_the_earlier_state(state);
    for (_, device) in list_records(&mut state["devices"]) {
        if let Some(workspaces) = device["workspaces"].as_array_mut() {
            workspaces.insert(0, json!(UNOPENED_WORKSPACE_ID));
        }
    }
}

fn trust_record_path(device: &TestDevice) -> PathBuf {
    device.data_directory.path().join(TRUSTED_DEVICES_FILE_NAME)
}

fn join_member(prepared: &PreparedWorkspace) -> Result<TestDevice, String> {
    let session = prepared
        .device
        .run(&json!({ "command": "start_pairing" }))?;
    let member = TestDevice::start()?;
    let code = read_text(&session, "/display_code")?;
    join_at_address(&member, &prepared.server.address, &code)?;
    prepared.device.run(&json!({
        "command": "approve_pairing",
        "code": session["code"],
        "workspace_ids": [prepared.workspace_id],
    }))?;
    finish_join(&|command| member.run(command))?;
    Ok(member)
}

fn update_account() -> Result<UpdatedAccount, TestCaseError> {
    let prepared = prepare_workspace().map_err(fail)?;
    let member = join_member(&prepared).map_err(fail)?;
    for device in [&prepared.device, &member] {
        fs::remove_file(trust_record_path(device)).map_err(fail)?;
    }
    prepared
        .server
        .rewrite_stored_state(return_to_the_earlier_state)
        .map_err(fail)?;
    wait_until_reachable(&prepared.device).map_err(fail)?;
    Ok(UpdatedAccount { prepared, member })
}

fn wait_until_reachable(device: &TestDevice) -> Result<(), String> {
    wait_for(REACHING_LIMIT, "the restarted app server", || {
        let health = device.run(&json!({ "command": "retry_server" }))?;
        Ok((health["reachable"] == json!(true)).then_some(()))
    })
}

fn read_status(device: &TestDevice) -> Result<Value, String> {
    device.run(&json!({ "command": "status" }))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(UPDATE_CASES))]

    #[test]
    fn test_prove_earlier_account_property_the_founder_keeps_its_data(
        look_count in 1..MOST_LOOKS,
    ) {
        let updated = update_account()?;
        let founder = &updated.prepared.device;

        for _ in 0..look_count {
            let status = read_status(founder).map_err(fail)?;
            let kept = &status["account"]["workspaces"][0]["id"];
            prop_assert_eq!(kept, &json!(updated.prepared.workspace_id));
        }

        let listed = list_device_views(founder).map_err(fail)?;
        prop_assert_eq!(listed.len(), 1);
        prop_assert_eq!(&listed[0]["is_this_device"], &json!(true));
        prop_assert_eq!(
            &listed[0]["device"]["workspaces"],
            &json!([updated.prepared.workspace_id])
        );
    }

    #[test]
    fn test_prove_earlier_account_property_a_damaged_record_is_kept(
        damaged_record in "[a-z]{1,20}",
    ) {
        let prepared = prepare_workspace().map_err(fail)?;
        let record_path = trust_record_path(&prepared.device);
        fs::write(&record_path, &damaged_record).map_err(fail)?;

        let refused = read_status(&prepared.device);

        let problem = refused.err().unwrap_or_default();
        prop_assert!(problem.contains(DAMAGED_RECORD), "{}", problem);
        let kept_record = fs::read_to_string(record_path).map_err(fail)?;
        prop_assert_eq!(kept_record, damaged_record);
    }

    #[test]
    fn test_renew_own_workspace_keys_property_the_opened_ones_are_kept(
        look_count in 1..MOST_LOOKS,
    ) {
        let prepared = prepare_workspace().map_err(fail)?;
        let founder = &prepared.device;
        fs::remove_file(trust_record_path(founder)).map_err(fail)?;
        prepared
            .server
            .rewrite_stored_state(list_an_unopened_workspace)
            .map_err(fail)?;

        for _ in 0..look_count {
            read_status(founder).map_err(fail)?;
        }

        let listed = list_device_views(founder).map_err(fail)?;
        prop_assert_eq!(
            &listed[0]["device"]["workspaces"],
            &json!([prepared.workspace_id])
        );
    }

    #[test]
    fn test_prove_earlier_account_property_a_joined_device_pairs_again(
        look_count in 1..MOST_LOOKS,
    ) {
        let updated = update_account()?;
        read_status(&updated.prepared.device).map_err(fail)?;

        for _ in 0..look_count {
            let refused = read_status(&updated.member);
            let problem = refused.err().unwrap_or_default();
            prop_assert!(problem.contains(PAIR_AGAIN), "{}", problem);
        }

        prop_assert!(!trust_record_path(&updated.member).exists());
    }

    #[test]
    fn test_prove_earlier_account_property_the_proof_is_made_only_once(
        look_count in 1..MOST_LOOKS,
    ) {
        let updated = update_account()?;
        let founder = &updated.prepared.device;
        read_status(founder).map_err(fail)?;
        let first_record =
            fs::read(trust_record_path(founder)).map_err(fail)?;

        for _ in 0..look_count {
            read_status(founder).map_err(fail)?;
        }

        let kept_record =
            fs::read(trust_record_path(founder)).map_err(fail)?;
        prop_assert_eq!(kept_record, first_record);
    }

    #[test]
    fn test_prove_earlier_account_property_devices_can_pair_again(
        look_count in 1..MOST_LOOKS,
    ) {
        let updated = update_account()?;
        let founder = &updated.prepared.device;
        for _ in 0..look_count {
            read_status(founder).map_err(fail)?;
        }

        updated
            .member
            .run(&json!({ "command": "forget_this_device" }))
            .map_err(fail)?;
        let newcomer = join_member(&updated.prepared).map_err(fail)?;

        let listed = list_device_views(founder).map_err(fail)?;
        prop_assert_eq!(listed.len(), 2);
        let seen_by_newcomer = list_device_views(&newcomer).map_err(fail)?;
        prop_assert_eq!(seen_by_newcomer.len(), 2);
    }
}
