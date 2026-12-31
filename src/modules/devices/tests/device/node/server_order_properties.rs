use agon_modules::devices::{
    NO_COURIER, OwnServerRoute, ServerAddress, ServerGroup,
    drop_removed_servers, order_server_addresses,
};
use agon_shared::encryption::DeviceIdentity;
use agon_shared::ids::DeviceId;
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::Index;

use crate::support::address_strategies::server_address_strategy;
use crate::support::granted_devices::begin_record;
use crate::support::group_strategies::{group_strategy, hex_key};
use crate::support::peer_samples::any_peer_address;
use crate::support::property_failure::fail;

const MOST_REMOVALS: usize = 4;
const LOOPBACK_ADDRESS: &str = "http://127.0.0.1:8731";

fn identity_of(address: &ServerAddress) -> String {
    match address {
        ServerAddress::Web(web_address) => web_address.clone(),
        ServerAddress::Peer(peer_address) => hex_key(peer_address),
    }
}

proptest! {
    #[test]
    fn test_order_server_addresses_property_lists_each_server_once(
        primary in server_address_strategy(),
        group in proptest::option::of(group_strategy()),
    ) {
        let ordered = order_server_addresses(&primary, group.as_ref(), None);
        let identities: Vec<String> =
            ordered.iter().map(identity_of).collect();
        let mut unique = identities.clone();
        unique.sort();
        unique.dedup();

        prop_assert_eq!(unique.len(), identities.len());
        let member_count =
            group.as_ref().map_or(0, |group| group.members.len());
        prop_assert!(ordered.len() <= member_count + 1);
    }

    #[test]
    fn test_order_server_addresses_property_a_former_server_is_never_asked(
        former in any_peer_address(),
        group in group_strategy(),
    ) {
        let is_member = group.members.iter().any(|member| {
            member.address.endpoint_public_key == former.endpoint_public_key
        });
        prop_assume!(!is_member);
        let former_key = hex_key(&former);

        let primary = ServerAddress::Peer(former);
        let ordered = order_server_addresses(&primary, Some(&group), None);

        prop_assert_eq!(ordered.len(), group.members.len());
        let asked = ordered.iter().map(identity_of);
        prop_assert!(!asked.collect::<Vec<_>>().contains(&former_key));
    }

    #[test]
    fn test_drop_removed_servers_property_only_removed_ones_go(
        former in any_peer_address(),
        group in group_strategy(),
        removals in vec(any::<bool>(), MOST_REMOVALS),
        is_primary_a_member in any::<bool>(),
    ) {
        let founder = DeviceIdentity::generate().map_err(fail)?;
        let mut record = begin_record(&founder)?;
        let mut kept_keys = Vec::new();
        for (member, is_removed) in group.members.iter().zip(removals) {
            if is_removed {
                record.remove(&member.membership.device_id);
            } else {
                kept_keys.push(hex_key(&member.address));
            }
        }
        let primary = if is_primary_a_member {
            group.members[0].address.clone()
        } else {
            former
        };
        let primary = ServerAddress::Peer(primary);

        let ordered = order_server_addresses(&primary, Some(&group), None);
        let trusted = drop_removed_servers(ordered.clone(), &group, &record);

        let mut expected: Vec<String> =
            ordered.iter().map(identity_of).collect();
        expected.retain(|key| kept_keys.contains(key));
        let asked: Vec<String> = trusted.iter().map(identity_of).collect();
        prop_assert_eq!(asked, expected);
    }

    #[test]
    fn test_drop_removed_servers_property_a_borrowed_key_hides_no_server(
        group in group_strategy(),
        borrowed in any::<Index>(),
        borrower in "[0-9a-f]{64}",
        borrows_the_door_too in any::<bool>(),
        is_borrower_first in any::<bool>(),
    ) {
        let founder = DeviceIdentity::generate().map_err(fail)?;
        let mut record = begin_record(&founder)?;
        let mut group = group;
        let honest = borrowed.get(&group.members).clone();
        let mut borrowing = honest.clone();
        borrowing.membership.device_id = DeviceId(borrower.clone());
        borrowing.membership.server_id = DeviceId(borrower);
        if !borrows_the_door_too {
            borrowing.address.door_public_key[0] ^= 1;
            borrowing.address.direct_addresses.clear();
        }
        let removed_id = borrowing.membership.device_id.clone();
        if is_borrower_first {
            group.members.insert(0, borrowing);
        } else {
            group.members.push(borrowing);
        }
        let honest_address = ServerAddress::Peer(honest.address);

        let ordered =
            order_server_addresses(&honest_address, Some(&group), None);
        record.remove(&removed_id);
        let trusted = drop_removed_servers(ordered.clone(), &group, &record);

        prop_assert!(ordered.contains(&honest_address));
        prop_assert!(trusted.contains(&honest_address));
    }

    #[test]
    fn test_order_server_addresses_property_a_server_alone_is_asked(
        primary in server_address_strategy(),
        has_saved_group in any::<bool>(),
    ) {
        let group = has_saved_group.then(ServerGroup::default);

        let ordered = order_server_addresses(&primary, group.as_ref(), None);

        prop_assert_eq!(ordered, vec![primary]);
    }

    #[test]
    fn test_order_server_addresses_property_a_group_replaces_a_web_server(
        web_address in prop_oneof![
            "https://10\\.0\\.0\\.[1-9]",
            "http://127\\.0\\.0\\.1:[1-9][0-9]{3}",
        ],
        group in group_strategy(),
    ) {
        let primary = ServerAddress::Web(web_address);

        let ordered = order_server_addresses(&primary, Some(&group), None);

        prop_assert!(!ordered.contains(&primary));
        prop_assert_eq!(ordered.len(), group.members.len());
    }

    #[test]
    fn test_order_server_addresses_property_puts_the_active_server_first(
        primary in server_address_strategy(),
        group in group_strategy(),
    ) {
        let ordered = order_server_addresses(&primary, Some(&group), None);
        let active_id = group.active_server_id().cloned();
        let active = group
            .members
            .iter()
            .find(|member| {
                Some(&member.membership.server_id) == active_id.as_ref()
            })
            .ok_or_else(|| TestCaseError::fail("the group has an active"))?;

        prop_assert_eq!(
            ordered.first(),
            Some(&ServerAddress::Peer(active.address.clone()))
        );
    }

    #[test]
    fn test_order_server_addresses_property_reaches_its_own_server_locally(
        group in group_strategy(),
        own_index in any::<prop::sample::Index>(),
    ) {
        let own_member = own_index.get(&group.members).clone();
        let local_address = ServerAddress::Web(LOOPBACK_ADDRESS.to_owned());
        let own_server = OwnServerRoute {
            endpoint_public_key: own_member.address.endpoint_public_key,
            local_address: local_address.clone(),
        };

        let ordered = order_server_addresses(
            &local_address,
            Some(&group),
            Some(&own_server),
        );

        prop_assert!(ordered.contains(&local_address));
        let own_peer_address = ServerAddress::Peer(own_member.address);
        prop_assert!(!ordered.contains(&own_peer_address));
        prop_assert_eq!(ordered.len(), group.members.len());
    }
}

fn courier_of(address: &ServerAddress) -> Option<[u8; 32]> {
    match address {
        ServerAddress::Peer(peer_address) => {
            Some(peer_address.courier_public_key)
        }
        ServerAddress::Web(_) => None,
    }
}

proptest! {
    #[test]
    fn test_order_server_addresses_property_a_known_courier_is_never_lost(
        group in group_strategy(),
        chosen in any::<prop::sample::Index>(),
        member_courier in proptest::option::of(any::<[u8; 32]>()),
        primary_courier in proptest::option::of(any::<[u8; 32]>()),
        has_same_door in any::<bool>(),
    ) {
        let mut group = group;
        let position = chosen.index(group.members.len());
        let member_courier = member_courier.unwrap_or(NO_COURIER);
        let primary_courier = primary_courier.unwrap_or(NO_COURIER);
        let member_address = &mut group.members[position].address;
        member_address.courier_public_key = member_courier;
        let mut primary = member_address.clone();
        primary.courier_public_key = primary_courier;
        if !has_same_door {
            primary.door_public_key[0] ^= 1;
        }
        let endpoint_key = hex_key(&primary);

        let primary = ServerAddress::Peer(primary);
        let ordered = order_server_addresses(&primary, Some(&group), None);

        let kept_couriers = Vec::from_iter(
            ordered
                .iter()
                .filter(|address| identity_of(address) == endpoint_key)
                .map(courier_of),
        );
        let takes_over = member_courier == NO_COURIER && has_same_door;
        let expected = if takes_over {
            primary_courier
        } else {
            member_courier
        };
        prop_assert_eq!(kept_couriers, vec![Some(expected)]);
    }
}
