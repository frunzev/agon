use proptest::prelude::*;
use serde_json::{Value, json};

use crate::support::answer_changing_server::{AnswerChange, ChangedRoute};
use crate::support::join_finishing::finish_join;
use crate::support::property_failure::fail;
use crate::support::response_rewriting::shift_first_byte;
use crate::support::tampered_answer_properties::tampered_desk::TamperedDesk;
use crate::support::test_device::TestDevice;

const PLANTING_CASES: u32 = 2;
const MOST_READS: usize = 3;
const WORKSPACE_NAME_PATTERN: &str = "[a-z]{3,10}";
const DEVICES_ROUTE: &str = "/devices";
const ACCOUNTS_ROUTE: &str = "/accounts";
const PLANTED_ID: &str = "00000000000000000000000000000000";
const PLANTED_WORKSPACE_ID: &str = "00000000-0000-4000-8000-000000000001";
const ALTERED_DEVICES: [AnswerChange; 4] = [
    alter_every_role,
    alter_every_name,
    alter_every_sealing_key,
    drop_every_grant,
];
const UNUSABLE_SEALING_KEYS: [AnswerChange; 2] =
    [alter_every_sealing_key, shorten_every_sealing_key];

#[derive(Debug)]
struct ApproverReads<Answer> {
    before: Answer,
    while_changed: Vec<Result<Answer, String>>,
    after: Answer,
}

fn list_changed_devices(devices: &mut Value) -> &mut [Value] {
    devices
        .as_array_mut()
        .map(Vec::as_mut_slice)
        .unwrap_or_default()
}

fn alter_every_role(devices: &mut Value) {
    for device in list_changed_devices(devices) {
        let other_role = if device["role"] == "client" {
            "client_and_runner"
        } else {
            "client"
        };
        device["role"] = json!(other_role);
    }
}

fn alter_every_name(devices: &mut Value) {
    for device in list_changed_devices(devices) {
        device["name"] = json!("another-laptop");
    }
}

fn alter_every_sealing_key(devices: &mut Value) {
    for device in list_changed_devices(devices) {
        shift_first_byte(&mut device["sealing_public_key"]);
    }
}

fn shorten_every_sealing_key(devices: &mut Value) {
    for device in list_changed_devices(devices) {
        device["sealing_public_key"] = json!([7]);
    }
}

fn drop_every_grant(devices: &mut Value) {
    for device in list_changed_devices(devices) {
        device["grant"] = Value::Null;
    }
}

fn plant_device(devices: &mut Value) {
    let Some(listed) = devices.as_array_mut() else {
        return;
    };
    let Some(mut planted) = listed.first().cloned() else {
        return;
    };
    planted["id"] = json!(PLANTED_ID);
    shift_first_byte(&mut planted["signing_public_key"]);
    listed.push(planted);
}

fn plant_workspace(account: &mut Value) {
    let mut workspace = account["workspaces"][0].clone();
    workspace["id"] = json!(PLANTED_WORKSPACE_ID);
    let mut sealed_key = account["sealed_workspace_keys"][0].clone();
    sealed_key["workspace_id"] = json!(PLANTED_WORKSPACE_ID);
    let planted_parts = [
        ("workspaces", workspace),
        ("sealed_workspace_keys", sealed_key),
    ];
    for (field, planted) in planted_parts {
        if let Some(listed) = account[field].as_array_mut() {
            listed.push(planted);
        }
    }
}

fn change_own_role(account: &mut Value) {
    account["device"]["role"] = json!("runner");
}

fn list_devices(device: &TestDevice) -> Result<Value, String> {
    device.run(&json!({ "command": "list_devices" }))
}

fn list_device_keys(device: &TestDevice) -> Result<Vec<Value>, String> {
    let listed = list_devices(device)?;
    let mut device_keys = Vec::new();
    for entry in listed.as_array().into_iter().flatten() {
        device_keys.push(entry["device"]["signing_public_key"].clone());
    }
    Ok(device_keys)
}

fn read_account(device: &TestDevice) -> Result<Value, String> {
    let status = device.run(&json!({ "command": "status" }))?;
    Ok(status["account"].clone())
}

fn join_second_device(
    desk: &TamperedDesk,
) -> Result<TestDevice, TestCaseError> {
    let waiting = desk.start_join().map_err(fail)?;
    desk.approve(&waiting).map_err(fail)?;
    finish_join(&|command| waiting.joiner.run(command)).map_err(fail)?;
    Ok(waiting.joiner)
}

fn read_around_change<Answer>(
    read_count: usize,
    changed_route: ChangedRoute,
    read: fn(&TestDevice) -> Result<Answer, String>,
) -> Result<ApproverReads<Answer>, TestCaseError> {
    let desk = TamperedDesk::open().map_err(fail)?;
    let before = read(&desk.approver).map_err(fail)?;

    desk.server.change_answers(changed_route);
    let mut while_changed = Vec::new();
    for _ in 0..read_count {
        while_changed.push(read(&desk.approver));
    }

    desk.server.answer_honestly();
    let after = read(&desk.approver).map_err(fail)?;
    Ok(ApproverReads {
        before,
        while_changed,
        after,
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(PLANTING_CASES))]

    #[test]
    fn test_list_devices_property_a_planted_device_is_never_listed(
        read_count in 1..=MOST_READS,
    ) {
        let planting = ChangedRoute {
            route_start: DEVICES_ROUTE,
            change: plant_device,
        };

        let reads =
            read_around_change(read_count, planting, list_device_keys)?;

        prop_assert_eq!(reads.before.len(), 1);
        for planted_read in reads.while_changed {
            prop_assert_eq!(planted_read, Ok(reads.before.clone()));
        }
    }

    #[test]
    fn test_list_devices_property_an_altered_device_is_never_listed(
        position in 0..ALTERED_DEVICES.len(),
    ) {
        let desk = TamperedDesk::open().map_err(fail)?;
        let joiner = join_second_device(&desk)?;

        desk.server.change_answers(ChangedRoute {
            route_start: DEVICES_ROUTE,
            change: ALTERED_DEVICES[position],
        });
        let listed_by_approver = list_devices(&desk.approver);
        let listed_by_joiner = list_devices(&joiner);

        prop_assert_eq!(listed_by_approver, Ok(json!([])));
        prop_assert_eq!(listed_by_joiner, Ok(json!([])));
    }

    #[test]
    fn test_refresh_saved_account_property_a_planted_workspace_never_opens(
        read_count in 1..=MOST_READS,
    ) {
        let planting = ChangedRoute {
            route_start: ACCOUNTS_ROUTE,
            change: plant_workspace,
        };

        let reads = read_around_change(read_count, planting, read_account)?;

        for planted_read in reads.while_changed {
            let account = planted_read.map_err(fail)?;
            prop_assert_eq!(
                &account["workspaces"],
                &reads.before["workspaces"]
            );
        }
    }

    #[test]
    fn test_refresh_saved_account_property_the_server_cannot_change_the_role(
        read_count in 1..=MOST_READS,
    ) {
        let demotion = ChangedRoute {
            route_start: ACCOUNTS_ROUTE,
            change: change_own_role,
        };

        let reads = read_around_change(read_count, demotion, read_account)?;

        for changed_read in reads.while_changed {
            prop_assert!(changed_read.is_err(), "{:?}", changed_read);
        }
        prop_assert_eq!(
            &reads.after["device"]["role"],
            &reads.before["device"]["role"]
        );
    }

    #[test]
    fn test_add_device_to_workspace_property_a_changed_key_adds_nobody(
        name in WORKSPACE_NAME_PATTERN,
    ) {
        let desk = TamperedDesk::open().map_err(fail)?;
        let joiner = join_second_device(&desk)?;
        let joined_account = read_account(&joiner).map_err(fail)?;
        let workspace = desk
            .approver
            .run(&json!({ "command": "create_workspace", "name": name }))
            .map_err(fail)?;
        let add_device = json!({
            "command": "add_device_to_workspace",
            "workspace_id": workspace["id"],
            "device_id": joined_account["device"]["id"],
        });

        for change in UNUSABLE_SEALING_KEYS {
            desk.server.change_answers(ChangedRoute {
                route_start: DEVICES_ROUTE,
                change,
            });
            let refused = desk.approver.run(&add_device);
            prop_assert!(refused.is_err(), "{:?}", refused);
        }

        desk.server.answer_honestly();
        let added = desk.approver.run(&add_device);
        prop_assert_eq!(added, Ok(Value::Null));
    }
}
