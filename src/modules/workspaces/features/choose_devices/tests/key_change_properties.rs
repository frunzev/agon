use agon_modules::workspaces::{
    AddWorkspaceDeviceRequest, ChangeWorkspaceKeyRequest,
};
use agon_shared::ids::DeviceId;
use axum::http::{Method, StatusCode};
use proptest::collection::vec;
use proptest::prelude::*;

use crate::made_up_account::{
    MadeUpServer, WORKSPACE_COUNT, any_people, key_number, place_people,
    rewrite_book, workspace_number,
};

const MOST_PEOPLE: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Naming {
    GetsTheKey,
    LeftOut,
    Forgotten,
    NamedTwice,
}

fn any_naming() -> impl Strategy<Value = Naming> {
    prop_oneof![
        8 => Just(Naming::GetsTheKey),
        4 => Just(Naming::LeftOut),
        1 => Just(Naming::Forgotten),
        1 => Just(Naming::NamedTwice),
    ]
}

proptest! {
    #[test]
    fn test_change_key_property_every_member_is_named_exactly_once(
        people in any_people(),
        place in 0..WORKSPACE_COUNT,
        naming in vec(any_naming(), MOST_PEOPLE),
        names_strangers in proptest::bool::weighted(0.1),
        (stored, expected_one, offered) in prop_oneof![
            4 => (0..3_u64).prop_map(|stored| (stored, stored, stored + 1)),
            1 => (0..3_u64, 0..3_u64, 0..4_u64),
        ],
    ) {
        let (mut account, identities) = place_people(&people);
        let workspace_id = workspace_number(place);
        rewrite_book(&mut account.book, |saved| {
            saved.workspaces_needing_new_key.insert(workspace_id);
        });
        let mut new_keys = Vec::new();
        let mut left_out = Vec::new();
        let mut names_all_once = true;
        for (number, identity) in identities.iter().enumerate() {
            let device_id = identity.device_id();
            let is_member =
                people[number].places[place] && !people[number].is_revoked;
            if people[number].places[place] {
                let key = key_number(workspace_id, stored);
                rewrite_book(&mut account.book, |saved| {
                    saved.replace_key(&device_id, key);
                });
            }
            let is_named = is_member
                || names_strangers && naming[number] != Naming::Forgotten;
            if !is_named {
                continue;
            }
            names_all_once &= is_member
                && matches!(
                    naming[number],
                    Naming::GetsTheKey | Naming::LeftOut
                );
            let new_key = AddWorkspaceDeviceRequest {
                device_id: device_id.clone(),
                sealed_workspace_key: key_number(workspace_id, offered),
            };
            match naming[number] {
                Naming::GetsTheKey => new_keys.push(new_key),
                Naming::LeftOut => left_out.push(device_id),
                Naming::Forgotten => {}
                Naming::NamedTwice => {
                    new_keys.push(new_key);
                    left_out.push(device_id);
                }
            }
        }
        let request = ChangeWorkspaceKeyRequest {
            expected_generation: expected_one,
            new_keys,
            left_out,
        };
        let recipients: Vec<DeviceId> =
            request.new_keys.iter().map(|key| key.device_id.clone()).collect();
        let path = format!("/workspaces/{}/key", workspace_id.0);
        let is_opened = account
            .devices
            .keys()
            .any(|device_id| account.opens(device_id, workspace_id));
        let current = if is_opened { stored } else { 0 };

        for (person, identity) in people.iter().zip(&identities) {
            let server = MadeUpServer::with(account.clone());

            let answer = server.ask(identity, &Method::PUT, &path, &request);

            let after = server.account();
            let sender_id = identity.device_id();
            let is_changed = person.is_client
                && !person.is_revoked
                && person.places[place]
                && expected_one >= current
                && (request.new_keys.is_empty()
                    || offered == expected_one + 1)
                && names_all_once
                && recipients.contains(&sender_id);
            prop_assert_eq!(
                answer.status == StatusCode::NO_CONTENT,
                is_changed
            );
            if !is_changed {
                prop_assert_eq!(&after, &account);
                continue;
            }
            prop_assert_eq!(after.book.list_needing_new_key().count(), 0);
            for device_id in account.devices.keys() {
                let is_recipient = recipients.contains(device_id);
                let key = after.book.find_key(device_id, workspace_id);
                let was = account.book.find_key(device_id, workspace_id);
                let new = key_number(workspace_id, offered);
                prop_assert_eq!(
                    after.book.has_unread_key(device_id),
                    is_recipient
                );
                let expected = if is_recipient { Some(&new) } else { was };
                prop_assert_eq!(key, expected);
            }
        }
    }
}
