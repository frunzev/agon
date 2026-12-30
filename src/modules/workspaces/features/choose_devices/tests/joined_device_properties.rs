use agon_modules::workspaces::grant_to_joined_device;
use proptest::option;
use proptest::prelude::*;

use crate::made_up_account::{
    WORKSPACE_COUNT, any_people, key_number, place_people, workspace_number,
};

proptest! {
    #[test]
    fn test_grant_to_joined_device_property_only_its_approver_grants_a_place(
        people in any_people(),
        place in 0..WORKSPACE_COUNT,
        generation in prop_oneof![3 => Just(0_u64), 1 => 1..3_u64],
        let_in_by in option::weighted(0.8, 0..2_usize),
    ) {
        let (mut account, identities) = place_people(&people);
        let approver_id = identities[0].device_id();
        let joined_id = identities[1].device_id();
        let joined =
            account.devices.get_mut(&joined_id).expect("they exist");
        joined.let_in_by =
            let_in_by.map(|number| identities[number].device_id());
        let workspace_id = workspace_number(place);
        let sealed_key = key_number(workspace_id, generation);
        let before = account.clone();

        let granted = grant_to_joined_device(
            &mut account,
            &approver_id,
            &joined_id,
            &sealed_key,
        );

        let may_grant = people[0].places[place]
            && generation == 0
            && let_in_by == Some(0)
            && !people[1].is_revoked;
        prop_assert_eq!(granted.is_ok(), may_grant);
        if may_grant {
            let stored = account.book.find_key(&joined_id, workspace_id);
            prop_assert_eq!(stored, Some(&sealed_key));
            prop_assert!(account.is_in(&joined_id, workspace_id));
        } else {
            prop_assert_eq!(account, before);
        }
    }
}
