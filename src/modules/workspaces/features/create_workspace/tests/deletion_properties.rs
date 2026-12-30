use std::collections::BTreeSet;

use axum::http::{Method, StatusCode};
use proptest::prelude::*;

use crate::made_up_account::{
    MadeUpServer, WORKSPACE_COUNT, any_people, place_people, rewrite_book,
    workspace_number,
};

proptest! {
    #[test]
    fn test_delete_workspace_property_nothing_of_it_is_left(
        people in any_people(),
        place in 0..WORKSPACE_COUNT,
        busy in any::<[bool; WORKSPACE_COUNT]>(),
    ) {
        let (mut account, identities) = place_people(&people);
        account.busy_workspaces = (0..WORKSPACE_COUNT)
            .filter(|place| busy[*place])
            .map(workspace_number)
            .collect();
        let workspace_id = workspace_number(place);
        rewrite_book(&mut account.book, |saved| {
            saved.workspaces_needing_new_key.insert(workspace_id);
        });
        let path = format!("/workspaces/{}", workspace_id.0);

        for (person, identity) in people.iter().zip(&identities) {
            let server = MadeUpServer::with(account.clone());

            let answer = server.ask(identity, &Method::DELETE, &path, &());

            let after = server.account();
            let is_allowed = person.is_client
                && !person.is_revoked
                && person.places[place];
            if !is_allowed || busy[place] {
                let expected = if is_allowed {
                    StatusCode::CONFLICT
                } else {
                    StatusCode::FORBIDDEN
                };
                prop_assert_eq!(answer.status, expected);
                prop_assert_eq!(&after, &account);
                continue;
            }
            prop_assert_eq!(answer.status, StatusCode::NO_CONTENT);
            prop_assert_eq!(&after.heard_deletions, &vec![workspace_id]);
            prop_assert!(after.book.find(workspace_id).is_none());
            prop_assert_eq!(after.book.list_needing_new_key().count(), 0);
            for (device_id, device) in &after.devices {
                let before = &account.devices[device_id];
                let mut expected = before.workspaces.clone();
                expected.retain(|kept| *kept != workspace_id);
                prop_assert_eq!(&device.workspaces, &expected);
                let kept_keys: BTreeSet<_> = after
                    .book
                    .list_keys(device_id)
                    .iter()
                    .map(|key| key.workspace_id)
                    .collect();
                prop_assert_eq!(kept_keys, expected.into_iter().collect());
            }
        }
    }

    #[test]
    fn test_delete_workspace_property_the_last_one_stays(
        people in any_people(),
    ) {
        let (mut account, identities) = place_people(&people);
        let founder = &identities[0];
        for place in 0..WORKSPACE_COUNT {
            let id = founder.device_id();
            let device = account.devices.get_mut(&id).expect("they exist");
            device.is_client = true;
            device.is_revoked = false;
            if !device.workspaces.contains(&workspace_number(place)) {
                device.workspaces.push(workspace_number(place));
            }
        }
        let server = MadeUpServer::with(account);

        let mut statuses = Vec::new();
        for place in 0..WORKSPACE_COUNT {
            let path = format!("/workspaces/{}", workspace_number(place).0);
            let answer = server.ask(founder, &Method::DELETE, &path, &());
            statuses.push(answer.status);
        }

        let mut expected = vec![StatusCode::NO_CONTENT; WORKSPACE_COUNT];
        expected[WORKSPACE_COUNT - 1] = StatusCode::CONFLICT;
        prop_assert_eq!(statuses, expected);
        prop_assert_eq!(
            server.account().list_ids(),
            vec![workspace_number(WORKSPACE_COUNT - 1)]
        );
    }
}
