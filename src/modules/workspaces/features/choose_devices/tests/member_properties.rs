use agon_modules::workspaces::{AddWorkspaceDeviceRequest, WorkspaceState};
use axum::http::{Method, StatusCode};
use proptest::prelude::*;
use proptest::sample::Index;

use crate::made_up_account::{
    MadeUpServer, WORKSPACE_COUNT, any_people, key_number, place_people,
    rewrite_book, workspace_number,
};

proptest! {
    #[test]
    fn test_add_device_property_a_device_brings_nobody_into_a_foreign_place(
        people in any_people(),
        (place, key_place) in (0..WORKSPACE_COUNT, 0..WORKSPACE_COUNT),
        generation in 0..2_u64,
        (sender, added) in (any::<Index>(), any::<Index>()),
    ) {
        let (account, identities) = place_people(&people);
        let sender = sender.index(people.len());
        let added = added.index(people.len());
        let added_id = identities[added].device_id();
        let workspace_id = workspace_number(place);
        let request = AddWorkspaceDeviceRequest {
            device_id: added_id.clone(),
            sealed_workspace_key: key_number(
                workspace_number(key_place),
                generation,
            ),
        };
        let path = format!("/workspaces/{}/devices", workspace_id.0);
        let server = MadeUpServer::with(account.clone());

        let answer =
            server.ask(&identities[sender], &Method::POST, &path, &request);

        let after = server.account();
        if answer.status != StatusCode::OK {
            prop_assert_eq!(&after, &account);
            return Ok(());
        }
        let by = &people[sender];
        prop_assert!(!by.is_revoked && by.places[place]);
        prop_assert!(by.is_client || sender == added);
        prop_assert!(!people[added].is_revoked);
        prop_assert_eq!(place, key_place);
        prop_assert!(after.is_in(&added_id, workspace_id));
        let stored = after.book.find_key(&added_id, workspace_id);
        prop_assert_eq!(stored, Some(&request.sealed_workspace_key));
        let waits_for_it = after.book.has_unread_key(&added_id);
        prop_assert_eq!(waits_for_it, sender != added);
        let shares_every_place = (0..WORKSPACE_COUNT)
            .all(|other| by.places[other] || !people[added].places[other]);
        prop_assert!(shares_every_place);
        for (other_id, device) in &after.devices {
            if *other_id != added_id {
                prop_assert_eq!(device, &account.devices[other_id]);
            }
        }
    }

    #[test]
    fn test_add_device_property_the_current_key_lets_a_new_device_in(
        people in any_people(),
        place in 0..WORKSPACE_COUNT,
        generation in 0..5_u64,
        offered in 0..5_u64,
    ) {
        let (mut account, identities) = place_people(&people);
        let workspace_id = workspace_number(place);
        let founder = identities[0].device_id();
        let newcomer = identities[1].device_id();
        let device = account.devices.get_mut(&founder).expect("they exist");
        device.is_client = true;
        device.is_revoked = false;
        device.workspaces =
            (0..WORKSPACE_COUNT).map(workspace_number).collect();
        let device = account.devices.get_mut(&newcomer).expect("they exist");
        device.is_revoked = false;
        account.let_out(&newcomer, workspace_id);
        for identity in &identities {
            let key = key_number(workspace_id, generation);
            rewrite_book(&mut account.book, |saved| {
                saved.replace_key(&identity.device_id(), key);
            });
        }
        rewrite_book(&mut account.book, |saved| {
            saved.drop_key(&newcomer, workspace_id);
        });
        let request = AddWorkspaceDeviceRequest {
            device_id: newcomer.clone(),
            sealed_workspace_key: key_number(workspace_id, offered),
        };
        let path = format!("/workspaces/{}/devices", workspace_id.0);
        let server = MadeUpServer::with(account);

        let answer =
            server.ask(&identities[0], &Method::POST, &path, &request);

        let is_current = offered == generation;
        let expected = if is_current {
            StatusCode::OK
        } else {
            StatusCode::PRECONDITION_REQUIRED
        };
        prop_assert_eq!(answer.status, expected);
        let after = server.account();
        prop_assert_eq!(after.is_in(&newcomer, workspace_id), is_current);
        prop_assert_eq!(after.book.has_unread_key(&newcomer), is_current);
    }

    #[test]
    fn test_remove_device_property_a_workspace_keeps_a_client(
        people in any_people(),
        place in 0..WORKSPACE_COUNT,
        keeps_backup in any::<bool>(),
        (sender, leaving) in (any::<Index>(), any::<Index>()),
    ) {
        let (mut account, identities) = place_people(&people);
        let sender = sender.index(people.len());
        let leaving = leaving.index(people.len());
        let leaving_id = identities[leaving].device_id();
        if keeps_backup {
            account.backup_keepers.insert(leaving_id.clone());
        }
        let workspace_id = workspace_number(place);
        let path =
            format!("/workspaces/{}/devices/{}", workspace_id.0, leaving_id.0);
        let server = MadeUpServer::with(account.clone());

        let answer =
            server.ask(&identities[sender], &Method::DELETE, &path, &());

        let after = server.account();
        let by = &people[sender];
        let is_allowed = by.is_client && !by.is_revoked && by.places[place];
        let stays_open = identities.iter().any(|other| {
            let other_id = other.device_id();
            other_id != leaving_id && account.opens(&other_id, workspace_id)
        });
        let is_member = people[leaving].places[place];
        let facts = (is_allowed, keeps_backup, stays_open, is_member);
        let expected = match facts {
            (false, ..) => StatusCode::FORBIDDEN,
            (true, true, ..) | (true, false, false, _) => StatusCode::CONFLICT,
            (true, false, true, false) => StatusCode::NOT_FOUND,
            (true, false, true, true) => StatusCode::NO_CONTENT,
        };
        prop_assert_eq!(answer.status, expected);
        if expected != StatusCode::NO_CONTENT {
            prop_assert_eq!(&after, &account);
            return Ok(());
        }
        prop_assert!(!after.is_in(&leaving_id, workspace_id));
        prop_assert!(after.book.find_key(&leaving_id, workspace_id).is_none());
        let waiting: Vec<_> = after.book.list_needing_new_key().collect();
        prop_assert_eq!(waiting, vec![workspace_id]);
        for (other_id, device) in &after.devices {
            if *other_id != leaving_id {
                prop_assert_eq!(device, &account.devices[other_id]);
            }
        }
    }
}
