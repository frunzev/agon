use agon_shared::ids::DeviceId;
use agon_workspaces::{
    AddWorkspaceDeviceRequest, CHOOSE_DEVICES_COMMAND_NAMES,
    ChooseDevicesCommand, RequestMethod, WorkspaceKeyring,
    answer_choose_devices_command,
};
use proptest::prelude::*;
use serde_json::{Value, json};

use crate::made_up_account::{MadeUpDesk, wait_for};
use crate::made_up_records::ListedDevice;
use crate::samples::{describe_device, fail, new_identity, workspace_number};

const OUTDATED: &str = "a workspace has a new key, so try again in a moment";

fn run(
    desk: &MadeUpDesk,
    name: &str,
    device_id: &DeviceId,
) -> Result<Result<Value, String>, TestCaseError> {
    let command: ChooseDevicesCommand = serde_json::from_value(json!({
        "command": name,
        "workspace_id": workspace_number(1),
        "device_id": device_id,
    }))
    .map_err(fail)?;
    let answer = wait_for(answer_choose_devices_command(desk, command))?;
    Ok(answer.map_err(|problem| problem.to_string()))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(32))]

    #[test]
    fn test_add_device_property_hands_the_whole_key_only_to_a_proven_device(
        generation in 0_usize..4,
        is_let_in in any::<bool>(),
        has_current_key in any::<bool>(),
    ) {
        let id = workspace_number(1);
        let desk = MadeUpDesk::holding(&[(id, generation)])?;
        let added = new_identity()?;
        desk.records().listed.push(ListedDevice {
            view: describe_device(&added),
            is_let_in,
            is_removed_here: false,
        });
        if !has_current_key {
            desk.records().listed[0].view.workspace_proofs.clear();
        }

        let added_id = added.device_id();
        let answer = run(&desk, "add_device_to_workspace", &added_id)?;

        if !has_current_key || !is_let_in {
            let problem = if has_current_key {
                format!("device {} was not found", added.device_id().0)
            } else {
                OUTDATED.to_owned()
            };
            prop_assert_eq!(answer, Err(problem));
            prop_assert!(desk.list_requests().is_empty());
            return Ok(());
        }
        prop_assert_eq!(answer, Ok(Value::Null));
        let path = format!("/workspaces/{}/devices", id.0);
        prop_assert_eq!(
            desk.list_requests(), vec![(RequestMethod::Post, path)]
        );
        let sent: AddWorkspaceDeviceRequest =
            serde_json::from_slice(&desk.records().requests[0].body)
                .map_err(fail)?;
        prop_assert_eq!(&sent.device_id, &added.device_id());
        let handed = [sent.sealed_workspace_key];
        let opened = WorkspaceKeyring::open_sealed_keys(&added, &handed)
            .map_err(fail)?;
        let own = desk.open_keyring().map_err(fail)?;
        prop_assert_eq!(
            opened.chain_for(id).map_err(fail)?.to_bytes(),
            own.chain_for(id).map_err(fail)?.to_bytes()
        );
    }

    #[test]
    fn test_remove_device_property_the_key_changes_unless_it_left_itself(
        is_own_device in any::<bool>(),
        is_refused in any::<bool>(),
    ) {
        let id = workspace_number(1);
        let desk = MadeUpDesk::holding(&[(id, 0)])?;
        let removed = if is_own_device {
            desk.identity.device_id()
        } else {
            new_identity()?.device_id()
        };
        if is_refused {
            desk.records().refusals.push_back(403);
        }

        let answer = run(&desk, "remove_device_from_workspace", &removed)?;

        let path = format!("/workspaces/{}/devices/{}", id.0, removed.0);
        let mut expected = vec![(RequestMethod::Delete, path)];
        if !is_refused && !is_own_device {
            let key_path = format!("/workspaces/{}/key", id.0);
            expected.push((RequestMethod::Put, key_path));
        }
        prop_assert_eq!(desk.list_requests(), expected);
        let is_refreshed = is_own_device && !is_refused;
        prop_assert_eq!(desk.records().refreshes, usize::from(is_refreshed));
        let refusal = "the app server answered 403: refused".to_owned();
        let expected =
            if is_refused { Err(refusal) } else { Ok(Value::Null) };
        prop_assert_eq!(answer, expected);
    }

    #[test]
    fn test_remove_device_property_no_identifier_leaves_its_path(
        text in "[a-z0-9-]{0,6}[/{}%.? é]{1,3}[a-z0-9]{0,6}",
    ) {
        let desk = MadeUpDesk::holding(&[(workspace_number(1), 0)])?;
        let removed = DeviceId(text.clone());

        let answer = run(&desk, "remove_device_from_workspace", &removed)?;

        let problem = format!("{text:?} cannot be used inside a route");
        prop_assert_eq!(answer, Err(problem));
        prop_assert!(desk.list_requests().is_empty());
    }

    #[test]
    fn test_choose_devices_command_property_unknown_fields_are_refused(
        name in prop::sample::select(CHOOSE_DEVICES_COMMAND_NAMES.to_vec()),
        field in "[a-z]{1,6}_x",
    ) {
        let mut command = json!({
            "command": name,
            "workspace_id": workspace_number(1),
            "device_id": "a",
        });
        let read = |command: &Value| {
            serde_json::from_value::<ChooseDevicesCommand>(command.clone())
        };

        prop_assert!(read(&command).is_ok());
        command[field] = json!(1);
        prop_assert!(read(&command).is_err());
    }
}
