use std::collections::BTreeSet;

use agon_modules::devices::{
    AppServersView, CopyView, DeviceRole, ServerGroup, ServerGroupView,
    ServerStanding, ThisDeviceStanding, count_changes_behind,
    describe_app_servers, describe_fresh_app_servers,
};
use agon_shared::ids::DeviceId;
use proptest::prelude::*;
use serde_json::{Value, json};

use crate::keep_backup::device::node::app_server_view_fixtures::{
    copy_of, device_with, group_of,
};

const MOST_MEMBERS: usize = 4;

fn server_row(device_id: &str, standing: &str, copy: &Value) -> Value {
    json!({ "device_id": device_id, "standing": standing, "copy": copy })
}

fn assert_encoded_servers(
    view: &AppServersView,
    expected_servers: &[Value],
    expected_standing: &str,
) {
    let encoded = serde_json::to_value(view).unwrap_or_default();

    let expected = json!({
        "servers": expected_servers,
        "this_device": expected_standing,
        "can_keep_backup": true,
        "requested_backups": [],
    });
    assert_eq!(encoded, expected);
}

fn role_strategy() -> impl Strategy<Value = DeviceRole> {
    prop_oneof![
        Just(DeviceRole::Client),
        Just(DeviceRole::Runner),
        Just(DeviceRole::ClientAndRunner),
    ]
}

proptest! {
    #[test]
    fn test_describe_app_servers_property_lists_the_active_server_first(
        member_count in 1..=MOST_MEMBERS,
        active_position in 0..MOST_MEMBERS,
        own_position in 0..=MOST_MEMBERS,
        role in role_strategy(),
    ) {
        let group = group_of(member_count, active_position);
        let own_id = DeviceId(format!("device-{own_position}"));
        let device = device_with(own_id.clone(), role);
        let active_device =
            DeviceId(format!("device-{}", active_position % member_count));

        let view = describe_app_servers(Some(&group), Some(&device));

        prop_assert_eq!(view.servers.len(), member_count);
        prop_assert_eq!(&view.servers[0].device_id, &active_device);
        prop_assert_eq!(view.servers[0].standing, ServerStanding::Active);
        for server in &view.servers[1..] {
            prop_assert_eq!(server.standing, ServerStanding::Backup);
        }
        let expected_standing = if own_id == active_device {
            ThisDeviceStanding::Active
        } else if own_position < member_count {
            ThisDeviceStanding::Backup
        } else {
            ThisDeviceStanding::None
        };
        prop_assert_eq!(view.this_device, expected_standing);
        prop_assert_eq!(view.can_keep_backup, role != DeviceRole::Runner);
    }

    #[test]
    fn test_describe_app_servers_property_no_group_keeps_no_backup(
        role in role_strategy(),
    ) {
        let device = device_with(DeviceId("device-0".to_owned()), role);

        let without_group = describe_app_servers(None, Some(&device));
        let unfounded = describe_app_servers(
            Some(&ServerGroup::default()),
            Some(&device),
        );
        let without_account = describe_app_servers(None, None);

        for view in [without_group, unfounded, without_account] {
            prop_assert!(view.servers.is_empty());
            prop_assert_eq!(view.this_device, ThisDeviceStanding::None);
            prop_assert!(!view.can_keep_backup);
        }
    }

    #[test]
    fn test_count_changes_behind_property_equals_active_minus_backup_revision(
        active_revision in any::<u64>(),
        backup_revision in any::<u64>(),
    ) {
        let changes_behind =
            count_changes_behind(active_revision, backup_revision);

        if backup_revision <= active_revision {
            prop_assert_eq!(changes_behind, active_revision - backup_revision);
        } else {
            prop_assert_eq!(changes_behind, 0);
        }
    }

    #[test]
    fn test_describe_fresh_app_servers_property_shows_only_backup_copies(
        member_count in 1..=MOST_MEMBERS,
        active_position in 0..MOST_MEMBERS,
        revision in any::<u64>(),
        verified_revision in any::<u64>(),
        recorded_count in 0..=MOST_MEMBERS,
    ) {
        let group = group_of(member_count, active_position);
        let device =
            device_with(DeviceId("device-0".to_owned()), DeviceRole::Client);
        let copies = (0..recorded_count)
            .map(|position| copy_of(position, verified_revision, 0))
            .collect();
        let fresh_view = ServerGroupView {
            group: group.clone(),
            standing: ServerStanding::Active,
            revision,
            copies,
            offline_devices: BTreeSet::new(),
            requested_backups: BTreeSet::new(),
            revocations: Vec::new(),
        };

        let view = describe_fresh_app_servers(&fresh_view, Some(&device));
        let without_copies = describe_app_servers(Some(&group), Some(&device));

        prop_assert_eq!(view.servers.len(), without_copies.servers.len());
        prop_assert_eq!(view.this_device, without_copies.this_device);
        for server in &view.servers {
            let recorded = fresh_view
                .copies
                .iter()
                .find(|copy| copy.device_id == server.device_id);
            let expected_copy = match recorded {
                Some(copy) if server.standing == ServerStanding::Backup => {
                    Some(CopyView {
                        changes_behind: revision
                            .saturating_sub(copy.verified_revision),
                        verified_at: copy.verified_at,
                    })
                }
                _ => None,
            };
            prop_assert_eq!(&server.copy, &expected_copy);
        }
    }

    #[test]
    fn test_describe_fresh_app_servers_property_a_backup_view_shows_no_copy(
        member_count in 1..=MOST_MEMBERS,
        verified_revision in any::<u64>(),
    ) {
        let device =
            device_with(DeviceId("device-0".to_owned()), DeviceRole::Client);
        let copies = (0..member_count)
            .map(|position| copy_of(position, verified_revision, 0))
            .collect();
        let fresh_view = ServerGroupView {
            group: group_of(member_count, 0),
            standing: ServerStanding::Backup,
            revision: u64::MAX,
            copies,
            offline_devices: BTreeSet::new(),
            requested_backups: BTreeSet::new(),
            revocations: Vec::new(),
        };

        let view = describe_fresh_app_servers(&fresh_view, Some(&device));

        prop_assert_eq!(view.servers.len(), member_count);
        for server in &view.servers {
            prop_assert!(server.copy.is_none());
        }
    }
}

#[test]
fn test_describe_app_servers_property_writes_the_status_field_shape() {
    let group = group_of(2, 0);
    let device =
        device_with(DeviceId("device-1".to_owned()), DeviceRole::Client);

    let view = describe_app_servers(Some(&group), Some(&device));

    let servers = [
        server_row("device-0", "active", &Value::Null),
        server_row("device-1", "backup", &Value::Null),
    ];
    assert_encoded_servers(&view, &servers, "backup");
}

#[test]
fn test_describe_fresh_app_servers_property_writes_the_copy_field_shape() {
    let group = group_of(3, 0);
    let device =
        device_with(DeviceId("device-0".to_owned()), DeviceRole::Client);
    let fresh_view = ServerGroupView {
        group,
        standing: ServerStanding::Active,
        revision: 10,
        copies: vec![copy_of(0, 9, 0), copy_of(1, 7, 90)],
        offline_devices: BTreeSet::new(),
        requested_backups: BTreeSet::new(),
        revocations: Vec::new(),
    };

    let view = describe_fresh_app_servers(&fresh_view, Some(&device));

    let lagging_copy = json!({
        "changes_behind": 3,
        "verified_at": "1970-01-01T00:01:30Z",
    });
    let servers = [
        server_row("device-0", "active", &Value::Null),
        server_row("device-1", "backup", &lagging_copy),
        server_row("device-2", "backup", &Value::Null),
    ];
    assert_encoded_servers(&view, &servers, "active");
}
