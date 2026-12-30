use agon_modules::devices::{NodeError, ServerGroup, check_server_group};
use agon_shared::encryption::ENDPOINT_PUBLIC_KEY_LENGTH;
use agon_shared::ids::DeviceId;
use proptest::collection::vec;
use proptest::prelude::*;
use tempfile::TempDir;

use crate::support::group_strategies::group_strategy;
use crate::support::node_access_properties::access_node::open_node;
use crate::support::property_failure::fail;

const STRANGER_SERVER_ID: &str = "not-a-member";
const MOST_OFFERS: usize = 6;

fn has_malformed_group_problem(outcome: &Result<(), NodeError>) -> bool {
    matches!(outcome, Err(NodeError::MalformedServerGroup(_)))
}

fn drop_term(mut group: ServerGroup) -> ServerGroup {
    group.term = None;
    group
}

fn offered_group_strategy() -> impl Strategy<Value = ServerGroup> {
    prop_oneof![
        group_strategy(),
        group_strategy().prop_map(drop_term),
        Just(ServerGroup::default()),
    ]
}

proptest! {
    #[test]
    fn test_check_server_group_property_accepts_every_group_a_server_keeps(
        group in proptest::option::of(group_strategy()),
    ) {
        let kept_group = group.unwrap_or_default();

        prop_assert!(check_server_group(&kept_group).is_ok());
    }

    #[test]
    fn test_check_server_group_property_refuses_members_without_a_term(
        group in group_strategy(),
    ) {
        let without_term = drop_term(group);

        let outcome = check_server_group(&without_term);

        prop_assert!(has_malformed_group_problem(&outcome));
    }

    #[test]
    fn test_check_server_group_property_refuses_a_term_naming_no_member(
        mut group in group_strategy(),
    ) {
        if let Some(term) = group.term.as_mut() {
            term.server_id = DeviceId(STRANGER_SERVER_ID.to_owned());
        }

        let outcome = check_server_group(&group);

        prop_assert!(has_malformed_group_problem(&outcome));
    }

    #[test]
    fn test_check_server_group_property_refuses_an_address_off_its_key(
        mut group in group_strategy(),
        member_index in any::<prop::sample::Index>(),
        other_key in any::<[u8; ENDPOINT_PUBLIC_KEY_LENGTH]>(),
    ) {
        let chosen = member_index.index(group.members.len());
        let member = &mut group.members[chosen];
        prop_assume!(other_key != member.membership.endpoint_public_key);
        member.address.endpoint_public_key = other_key;

        let outcome = check_server_group(&group);

        prop_assert!(has_malformed_group_problem(&outcome));
    }

    #[test]
    fn test_remember_server_group_property_keeps_the_last_group_not_outdated(
        offered_groups in vec(offered_group_strategy(), 1..MOST_OFFERS),
    ) {
        let data_directory = TempDir::new().map_err(fail)?;
        let node = open_node(&data_directory).map_err(fail)?;
        let mut expected: Option<ServerGroup> = None;

        for offered in offered_groups {
            let is_well_formed = check_server_group(&offered).is_ok();
            let remembered = node.remember_server_group(&offered);
            prop_assert_eq!(remembered.is_ok(), is_well_formed);
            let known_term =
                expected.as_ref().map_or(0, ServerGroup::term_number);
            if is_well_formed && offered.term_number() >= known_term {
                expected = Some(offered);
            }
        }

        let stored = node.device_files().load_server_group().map_err(fail)?;
        prop_assert_eq!(stored, expected);
    }
}
