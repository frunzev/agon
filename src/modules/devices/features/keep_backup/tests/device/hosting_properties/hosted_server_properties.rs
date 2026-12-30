use std::net::SocketAddr;

use agon_modules::devices::{ServerAddress, ServerGroup, ServerStanding};
use agon_shared::encryption::device_id_for;
use proptest::collection::vec;
use proptest::prelude::*;
use serde_json::{Value, json};

use crate::keep_backup::device::hosting_properties::local_announcements::watch_for_announcement;
use crate::support::hosting_properties::backup_group::shared_backup_group;
use crate::support::hosting_properties::hosting_desk::{
    heavy_cases, read_group_over_peer_link, read_hosted_peer_address,
    read_loopback_health, read_own_group, shared_hosting,
};
use crate::support::hosting_steps::{read_status, start_hosting_device};
use crate::support::json_text::read_text;
use crate::support::property_failure::fail;
use crate::support::server_access::{borrow_key_of, use_peer_server};
use crate::support::server_backups::{create_project, read_hosted_state};

const MISDIRECTED_ANSWER_START: &str = "HTTP/1.1 421";

fn the_only_member_id(group: &ServerGroup) -> Result<String, TestCaseError> {
    let [member] = group.members.as_slice() else {
        return Err(fail(format!("the group is not alone: {group:?}")));
    };
    Ok(member.membership.server_id.0.clone())
}

fn project_names_strategy() -> impl Strategy<Value = Vec<String>> {
    vec("[a-z]{3,10}", 1..4)
}

proptest! {
    #![proptest_config(heavy_cases(2))]

    #[test]
    fn test_hosted_app_server_start_property_both_routes_show_one_group(
        _round in 0_u8..2,
    ) {
        let hosting = shared_hosting().map_err(fail)?;
        let peer_address =
            read_hosted_peer_address(&hosting.device).map_err(fail)?;

        let over_loopback =
            read_own_group(&hosting.device, hosting.port).map_err(fail)?;
        let over_peer =
            read_group_over_peer_link(&hosting.device, &peer_address)
                .map_err(fail)?;

        prop_assert_eq!(&over_peer.group.term, &over_loopback.group.term);
        prop_assert_eq!(
            the_only_member_id(&over_peer.group)?,
            the_only_member_id(&over_loopback.group)?
        );
    }

    #[test]
    fn test_hosted_app_server_start_property_announces_the_server(
        _round in 0_u8..2,
    ) {
        let hosting = shared_hosting().map_err(fail)?;
        let peer_address =
            read_hosted_peer_address(&hosting.device).map_err(fail)?;

        let (_watch, announced) =
            watch_for_announcement(&peer_address).map_err(fail)?;
        let view =
            read_own_group(&hosting.device, hosting.port).map_err(fail)?;

        let peer_ports: Vec<u16> = peer_address
            .direct_addresses
            .iter()
            .map(SocketAddr::port)
            .collect();
        prop_assert!(peer_ports.contains(&announced.port), "{announced:?}");
        let server_id = the_only_member_id(&view.group)?;
        let full_name = &announced.full_name;
        prop_assert!(!full_name.contains(&server_id), "{announced:?}");
    }

    #[test]
    fn test_hosted_app_server_server_property_the_term_names_the_server(
        _round in 0_u8..2,
    ) {
        let hosting = shared_hosting().map_err(fail)?;

        let view =
            read_own_group(&hosting.device, hosting.port).map_err(fail)?;

        let member_id = the_only_member_id(&view.group)?;
        let term = view.group.term.as_ref();
        prop_assert_eq!(term.map(|term| term.server_id.0.clone()),
            Some(member_id.clone()));
        let member = &view.group.members[0].membership;
        let key_id = device_id_for(&member.server_signing_public_key);
        prop_assert_eq!(key_id.0, member_id);
        prop_assert_eq!(view.standing, ServerStanding::Active);
    }

    #[test]
    fn test_hosted_app_server_server_property_writes_reach_the_saved_state(
        project_names in project_names_strategy(),
    ) {
        let hosting = start_hosting_device().map_err(fail)?;
        let workspace_id =
            read_text(&hosting.account, "/workspaces/0/id").map_err(fail)?;

        let mut project_ids = Vec::new();
        for name in &project_names {
            let created = create_project(&hosting.device, &workspace_id, name);
            project_ids.push(created.map_err(fail)?);
        }
        let saved = read_hosted_state(&hosting.device).map_err(fail)?;
        let listed = hosting
            .device
            .run(&json!({
                "command": "list_projects",
                "workspace_id": workspace_id,
            }))
            .map_err(fail)?;

        let saved_text = saved["projects"].to_string();
        let listed_text = listed.to_string();
        for (name, project_id) in project_names.iter().zip(&project_ids) {
            prop_assert!(saved_text.contains(project_id), "{saved_text}");
            prop_assert!(listed_text.contains(name.as_str()), "{listed_text}");
        }
    }

    #[test]
    fn test_hosted_app_server_server_property_a_backup_refuses_requests(
        _round in 0_u8..2,
    ) {
        let group = shared_backup_group().map_err(fail)?;
        let health = read_loopback_health(group.backup_port).map_err(fail)?;
        let view = group.read_backup_group().map_err(fail)?;

        prop_assert!(health.starts_with(MISDIRECTED_ANSWER_START), "{health}");
        prop_assert_eq!(view.standing, ServerStanding::Backup);
    }

    #[test]
    fn test_hosted_app_server_endpoint_property_the_member_address_answers(
        request_count in 1_usize..3,
    ) {
        let hosting = shared_hosting().map_err(fail)?;
        let view =
            read_own_group(&hosting.device, hosting.port).map_err(fail)?;
        let member_address = &view.group.members[0].address;
        let caller_secret =
            borrow_key_of(&hosting.device).map_err(fail)?;

        let answered = use_peer_server(
            &caller_secret,
            member_address,
            async |server| {
                for _ in 0..request_count {
                    server.check_health().await?;
                }
                Ok(())
            },
        );

        prop_assert_eq!(answered, Ok(()));
    }

    #[test]
    fn test_hosted_app_server_endpoint_property_the_backup_member_is_hosted(
        _round in 0_u8..2,
    ) {
        let group = shared_backup_group().map_err(fail)?;
        let backup_address =
            read_hosted_peer_address(&group.backup).map_err(fail)?;

        let view = group.read_active_group().map_err(fail)?;

        let backup_member = view.group.members.iter().find(|member| {
            Some(&member.membership.server_id)
                != view.group.active_server_id()
        });
        let backup_key =
            backup_member.map(|member| member.address.endpoint_public_key);
        prop_assert_eq!(backup_key, Some(backup_address.endpoint_public_key));
    }

    #[test]
    fn test_hosted_app_server_public_address_property_round_trips_as_text(
        _round in 0_u8..2,
    ) {
        let hosting = shared_hosting().map_err(fail)?;
        let status = read_status(&hosting.device).map_err(fail)?;
        let address_text =
            read_text(&status, "/hosted_server_address").map_err(fail)?;

        let parsed = ServerAddress::parse(&address_text).map_err(fail)?;

        prop_assert_eq!(parsed.to_string(), address_text);
        prop_assert!(matches!(parsed, ServerAddress::Peer(_)));
    }

    #[test]
    fn test_hosted_app_server_public_address_property_ends_when_forgotten(
        _round in 0_u8..2,
    ) {
        let hosting = start_hosting_device().map_err(fail)?;

        let forgotten = hosting
            .device
            .run(&json!({ "command": "forget_this_device" }));
        let status = read_status(&hosting.device).map_err(fail)?;

        prop_assert_eq!(forgotten, Ok(Value::Null));
        prop_assert_eq!(&status["hosted_server_address"], &Value::Null);
    }

    #[test]
    fn test_hosted_app_server_public_address_property_matches_the_member(
        _round in 0_u8..2,
    ) {
        let hosting = shared_hosting().map_err(fail)?;
        let peer_address =
            read_hosted_peer_address(&hosting.device).map_err(fail)?;

        let view =
            read_own_group(&hosting.device, hosting.port).map_err(fail)?;

        let member = &view.group.members[0];
        prop_assert!(member.has_signed_address());
        prop_assert_eq!(
            member.address.door_public_key,
            peer_address.door_public_key
        );
        prop_assert_eq!(
            member.address.endpoint_public_key,
            peer_address.endpoint_public_key
        );
    }
}
