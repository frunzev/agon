use std::collections::{BTreeMap, BTreeSet};
use std::ops::{Range, RangeInclusive};

use chrono::DateTime;
use orchestration_core::chat_workspaces::list_chat_workspaces;
use orchestration_core::device::{
    Device, DeviceKind, DeviceRole, HardwareKeyKind,
};
use orchestration_core::identifiers::{DeviceId, WorkspaceId};
use proptest::collection::{btree_set, vec};
use proptest::prelude::*;
use proptest::sample::Index;
use uuid::Uuid;

const STARTER_NAME: &str = "starter";
const MOST_OTHER_DEVICES: usize = 4;
const WORKSPACE_NUMBERS: Range<u128> = 0..5;
const MOST_WORKSPACES: usize = 4;

fn any_workspaces(
    counts: RangeInclusive<usize>,
) -> impl Strategy<Value = BTreeSet<WorkspaceId>> {
    let any_workspace = WORKSPACE_NUMBERS
        .prop_map(|number| WorkspaceId(Uuid::from_u128(number)));
    btree_set(any_workspace, counts)
}

fn any_other_devices() -> impl Strategy<Value = Vec<Device>> {
    let any_membership = any_workspaces(0..=MOST_WORKSPACES);
    vec(any_membership, 0..=MOST_OTHER_DEVICES).prop_map(|memberships| {
        let mut devices = Vec::new();
        for (index, workspaces) in memberships.iter().enumerate() {
            let name = format!("other-{index}");
            devices.push(paired_device(&name, workspaces));
        }
        devices
    })
}

pub fn paired_device(
    name: &str,
    workspaces: &BTreeSet<WorkspaceId>,
) -> Device {
    Device {
        id: DeviceId(name.to_owned()),
        name: name.to_owned(),
        role: DeviceRole::Client,
        kind: DeviceKind::Computer,
        key_kind: HardwareKeyKind::Software,
        signing_public_key: Vec::new(),
        sealing_public_key: Vec::new(),
        workspaces: workspaces.iter().copied().collect(),
        workspace_proofs: BTreeMap::new(),
        paired_at: DateTime::UNIX_EPOCH,
        approved_by: None,
        grant: None,
        last_seen: DateTime::UNIX_EPOCH,
        revoked: false,
        peer_address: None,
        machine_fingerprint: None,
    }
}

fn list_account_workspaces(devices: &[Device]) -> BTreeSet<WorkspaceId> {
    let mut account_workspaces = BTreeSet::new();
    for device in devices {
        account_workspaces.extend(&device.workspaces);
    }
    account_workspaces
}

proptest! {
    #[test]
    fn test_list_chat_workspaces_property_a_paired_starter_names_its_own(
        starter_workspaces in any_workspaces(1..=MOST_WORKSPACES),
        mut devices in any_other_devices(),
        place in any::<Index>(),
    ) {
        let starter = paired_device(STARTER_NAME, &starter_workspaces);
        let starter_id = starter.id.clone();
        devices.insert(place.index(devices.len() + 1), starter);

        let chat_workspaces = list_chat_workspaces(&devices, &starter_id);

        prop_assert_eq!(chat_workspaces, starter_workspaces);
    }

    #[test]
    fn test_list_chat_workspaces_property_a_removed_starter_names_all(
        starter_workspaces in any_workspaces(0..=MOST_WORKSPACES),
        mut devices in any_other_devices(),
        place in any::<Index>(),
    ) {
        let removed_starter = Device {
            revoked: true,
            ..paired_device(STARTER_NAME, &starter_workspaces)
        };
        let starter_id = removed_starter.id.clone();
        devices.insert(place.index(devices.len() + 1), removed_starter);

        let chat_workspaces = list_chat_workspaces(&devices, &starter_id);

        prop_assert_eq!(chat_workspaces, list_account_workspaces(&devices));
    }

    #[test]
    fn test_list_chat_workspaces_property_a_starter_of_no_workspace_names_all(
        mut devices in any_other_devices(),
        place in any::<Index>(),
    ) {
        let starter = paired_device(STARTER_NAME, &BTreeSet::new());
        let starter_id = starter.id.clone();
        devices.insert(place.index(devices.len() + 1), starter);

        let chat_workspaces = list_chat_workspaces(&devices, &starter_id);

        prop_assert_eq!(chat_workspaces, list_account_workspaces(&devices));
    }

    #[test]
    fn test_list_chat_workspaces_property_an_unknown_starter_names_all(
        devices in any_other_devices(),
    ) {
        let unknown_id = DeviceId(STARTER_NAME.to_owned());

        let chat_workspaces = list_chat_workspaces(&devices, &unknown_id);

        prop_assert_eq!(chat_workspaces, list_account_workspaces(&devices));
    }
}
