use agon_modules::workspaces::{
    is_workspace_member, list_used_workspaces, refuse_last_client,
    require_device_access, require_whole_account,
};
use proptest::prelude::*;

use crate::made_up_account::{
    WORKSPACE_COUNT, any_people, place_people, workspace_number,
};

proptest! {
    #[test]
    fn test_require_device_access_property_needs_all_places_of_the_device(
        people in any_people(),
        is_let_in in any::<bool>(),
    ) {
        let (mut account, identities) = place_people(&people);
        let caller_id = identities[0].device_id();
        let device_id = identities[1].device_id();
        if is_let_in {
            let device = account.devices.get_mut(&device_id);
            device.expect("they exist").let_in_by = Some(caller_id.clone());
        }
        let used: Vec<usize> = (0..WORKSPACE_COUNT)
            .filter(|place| {
                people
                    .iter()
                    .any(|person| !person.is_revoked && person.places[*place])
            })
            .collect();
        let reaches_all = !used.is_empty()
            && used.iter().all(|place| people[0].places[*place]);
        let is_nowhere = people[1].places == [false; WORKSPACE_COUNT];
        let shares_all = (0..WORKSPACE_COUNT)
            .all(|place| people[0].places[place] || !people[1].places[place]);

        let access = require_device_access(&account, &caller_id, &device_id);
        let whole = require_whole_account(&account, &caller_id);
        let own = require_device_access(&account, &caller_id, &caller_id);

        let expected = if is_nowhere {
            is_let_in || reaches_all
        } else {
            shares_all
        };
        prop_assert_eq!(access.is_ok(), expected);
        prop_assert_eq!(whole.is_ok(), reaches_all);
        prop_assert!(own.is_ok());
        let used: Vec<_> = used.into_iter().map(workspace_number).collect();
        prop_assert_eq!(list_used_workspaces(&account), used);
    }

    #[test]
    fn test_refuse_last_client_property_another_client_must_stay(
        people in any_people(),
        place in 0..WORKSPACE_COUNT,
    ) {
        let (account, identities) = place_people(&people);
        let workspace_id = workspace_number(place);

        for (number, identity) in identities.iter().enumerate() {
            let device_id = identity.device_id();
            let others = people.iter().enumerate();
            let stays_open = others
                .filter(|(other, _)| *other != number)
                .any(|(_, person)| {
                    person.is_client
                        && !person.is_revoked
                        && person.places[place]
                });

            let answer =
                refuse_last_client(&account, &device_id, workspace_id);

            prop_assert_eq!(answer.is_ok(), stays_open);
            prop_assert_eq!(
                is_workspace_member(&account, &device_id, workspace_id),
                people[number].places[place]
            );
        }
    }
}
