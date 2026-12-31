use std::collections::BTreeSet;

use agon_modules::devices::{
    MOST_FORMER_SERVERS, ServerGroup, ServerMember, note_former_servers,
};
use agon_shared::ids::DeviceId;
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::Index;
use tempfile::TempDir;

use crate::support::group_strategies::group_strategy;
use crate::support::node_access_properties::access_node::open_node;
use crate::support::property_failure::fail;

const GROUP_CASES: u32 = 32;
const MOST_GROUPS: usize = 6;

fn servers_of(members: &[ServerMember]) -> BTreeSet<&DeviceId> {
    members
        .iter()
        .map(|member| &member.membership.server_id)
        .collect()
}

fn hosts_of(members: &[ServerMember]) -> Vec<&DeviceId> {
    members
        .iter()
        .map(|member| &member.membership.device_id)
        .collect()
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(GROUP_CASES))]

    #[test]
    fn test_note_former_servers_property_a_left_out_server_is_kept(
        left in group_strategy(),
        followed in group_strategy(),
        stays in vec(any::<bool>(), 0..MOST_GROUPS),
    ) {
        let mut followed = followed;
        for (member, stays) in left.members.iter().zip(stays) {
            if stays {
                followed.members.push(member.clone());
            }
        }

        let noted = note_former_servers(Vec::new(), &left, &followed);

        let expected: BTreeSet<&DeviceId> = servers_of(&left.members)
            .difference(&servers_of(&followed.members))
            .copied()
            .collect();
        prop_assert_eq!(servers_of(&noted), expected);
    }

    #[test]
    fn test_note_former_servers_property_a_borrowed_name_hides_no_server(
        left in group_strategy(),
        borrowed in any::<Index>(),
        borrower in "[0-9a-f]{64}",
    ) {
        let honest = borrowed.get(&left.members).clone();
        let mut borrowing = honest.clone();
        borrowing.membership.device_id = DeviceId(borrower);
        let followed = ServerGroup {
            members: vec![borrowing],
            ..ServerGroup::default()
        };

        let noted = note_former_servers(Vec::new(), &left, &followed);

        prop_assert_eq!(noted, left.members);
    }

    #[test]
    fn test_note_former_servers_property_a_new_name_replaces_the_old_one(
        left in group_strategy(),
        renamed in any::<Index>(),
        new_name in "[0-9a-f]{64}",
    ) {
        let mut followed = left.clone();
        let position = renamed.index(followed.members.len());
        followed.members[position].membership.server_id = DeviceId(new_name);

        let noted = note_former_servers(Vec::new(), &left, &followed);

        prop_assert!(noted.is_empty());
    }

    #[test]
    fn test_note_former_servers_property_newcomers_push_nobody_out(
        groups in vec(group_strategy(), 1..MOST_GROUPS * MOST_FORMER_SERVERS),
    ) {
        let mut noted = Vec::new();
        for left in &groups {
            let known = noted.clone();

            noted =
                note_former_servers(noted, left, &ServerGroup::default());

            let hosts = hosts_of(&noted);
            prop_assert!(hosts.starts_with(&hosts_of(&known)));
            prop_assert!(hosts.len() <= MOST_FORMER_SERVERS);
            let different_hosts: BTreeSet<&DeviceId> =
                hosts.iter().copied().collect();
            prop_assert_eq!(different_hosts.len(), hosts.len());
        }
    }

    #[test]
    fn test_remember_server_group_property_former_servers_are_saved(
        first in group_strategy(),
        second in group_strategy(),
        replaces_a_removed_leader in any::<bool>(),
    ) {
        let data_directory = TempDir::new().map_err(fail)?;
        let node = open_node(&data_directory).map_err(fail)?;
        let mut second = second;
        if let (Some(earlier), Some(later)) = (&first.term, &mut second.term) {
            later.number = earlier.number.saturating_add(1);
        }
        node.remember_server_group(&first).map_err(fail)?;

        if replaces_a_removed_leader {
            node.replace_removed_group(&second).map_err(fail)?;
        } else {
            node.remember_server_group(&second).map_err(fail)?;
        }

        let files = node.device_files();
        let saved = files.load_former_servers().map_err(fail)?;
        prop_assert_eq!(
            saved,
            note_former_servers(Vec::new(), &first, &second)
        );
        files.forget_server_group().map_err(fail)?;
        prop_assert!(files.load_former_servers().map_err(fail)?.is_empty());
    }
}
