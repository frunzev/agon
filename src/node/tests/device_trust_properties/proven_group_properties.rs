use orchestration_core::device::DeviceRole;
use orchestration_core::peer_address::PeerAddress;
use orchestration_core::server_group::ServerGroup;
use orchestration_node::device_trust::keep_proven_group;
use orchestration_node::node_error::NodeError;
use orchestration_security::identity::DeviceIdentity;
use orchestration_security::server_group::sign_server_term;
use orchestration_security::trust_record::TrustRecord;
use proptest::prelude::*;

use crate::support::granted_devices::{
    begin_record, client_role, describe_device, granted_after, let_in,
};
use crate::support::peer_samples::any_peer_address;
use crate::support::signed_groups::{sign_group, sign_member};
use crate::support::test_device::fail;

const GROUP_CASES: u32 = 24;
const LAST_TERM: u64 = 1_000;

#[derive(Debug)]
struct KnownGroup {
    founder: DeviceIdentity,
    backup_host: DeviceIdentity,
    record: TrustRecord,
    group: ServerGroup,
}

#[derive(Clone, Copy, Debug)]
enum MemberFlaw {
    HostedByAStranger,
    HostedByARunner,
    HostedByARemovedDevice,
    WithAnotherKey,
    WithoutSignature,
}

#[derive(Clone, Copy, Debug)]
enum TermFlaw {
    ClaimedByAStranger,
    ClaimedByAnotherMember,
    WithAnotherNumber,
    WithoutSignature,
}

fn any_member_flaw() -> impl Strategy<Value = MemberFlaw> {
    prop_oneof![
        Just(MemberFlaw::HostedByAStranger),
        Just(MemberFlaw::HostedByARunner),
        Just(MemberFlaw::HostedByARemovedDevice),
        Just(MemberFlaw::WithAnotherKey),
        Just(MemberFlaw::WithoutSignature),
    ]
}

fn any_term_flaw() -> impl Strategy<Value = TermFlaw> {
    prop_oneof![
        Just(TermFlaw::ClaimedByAStranger),
        Just(TermFlaw::ClaimedByAnotherMember),
        Just(TermFlaw::WithAnotherNumber),
        Just(TermFlaw::WithoutSignature),
    ]
}

fn build_group(
    addresses: (PeerAddress, PeerAddress),
    backup_role: DeviceRole,
    term_number: u64,
) -> Result<KnownGroup, TestCaseError> {
    let founder = DeviceIdentity::generate().map_err(fail)?;
    let backup_host = DeviceIdentity::generate().map_err(fail)?;
    let active_server = DeviceIdentity::generate().map_err(fail)?;
    let backup_server = DeviceIdentity::generate().map_err(fail)?;
    let mut record = begin_record(&founder)?;
    let backup_device = describe_device(&backup_host, backup_role);
    record.keep_proven(vec![let_in(
        backup_device,
        &founder,
        granted_after(1),
    )]);

    let active_member = sign_member(&founder, &active_server, addresses.0);
    let backup_member = sign_member(&backup_host, &backup_server, addresses.1);
    let mut group = sign_group(&founder, active_member, term_number);
    group.members.push(backup_member);
    Ok(KnownGroup {
        founder,
        backup_host,
        record,
        group,
    })
}

fn is_unproven(outcome: &Result<ServerGroup, NodeError>) -> bool {
    matches!(outcome, Err(NodeError::MalformedServerGroup(_)))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(GROUP_CASES))]

    #[test]
    fn test_keep_proven_group_property_a_trusted_group_stays_whole(
        addresses in (any_peer_address(), any_peer_address()),
        backup_role in client_role(),
        term_number in 1..LAST_TERM,
    ) {
        let known = build_group(addresses, backup_role, term_number)?;

        let kept = keep_proven_group(&known.record, known.group.clone());

        prop_assert_eq!(kept.map_err(fail)?, known.group);
    }

    #[test]
    fn test_keep_proven_group_property_an_unproven_member_is_dropped(
        addresses in (any_peer_address(), any_peer_address()),
        planted_address in any_peer_address(),
        flaw in any_member_flaw(),
    ) {
        let backup_role = match flaw {
            MemberFlaw::HostedByARunner => DeviceRole::Runner,
            _ => DeviceRole::Client,
        };
        let mut known = build_group(addresses, backup_role, 1)?;
        let backup = &mut known.group.members[1];
        match flaw {
            MemberFlaw::HostedByARunner => {}
            MemberFlaw::HostedByAStranger => {
                let stranger = DeviceIdentity::generate().map_err(fail)?;
                *backup = sign_member(&stranger, &stranger, planted_address);
            }
            MemberFlaw::HostedByARemovedDevice => {
                known.record.remove(&known.backup_host.device_id());
            }
            MemberFlaw::WithAnotherKey => {
                prop_assume!(planted_address != backup.address);
                backup.membership.endpoint_public_key =
                    planted_address.endpoint_public_key;
                backup.membership.door_public_key =
                    planted_address.door_public_key;
                backup.address = planted_address;
            }
            MemberFlaw::WithoutSignature => {
                backup.membership.signature = Vec::new();
            }
        }

        let kept = keep_proven_group(&known.record, known.group.clone())
            .map_err(fail)?;

        prop_assert_eq!(&kept.members[..], &known.group.members[..1]);
        prop_assert_eq!(kept.term, known.group.term);
    }

    #[test]
    fn test_keep_proven_group_property_only_the_signed_keys_may_move(
        addresses in (any_peer_address(), any_peer_address()),
        new_address in any_peer_address(),
        moved_member in 0_usize..2,
        keeps_keys in any::<bool>(),
    ) {
        let mut known = build_group(addresses, DeviceRole::Client, 1)?;
        let address = &mut known.group.members[moved_member].address;
        prop_assume!(new_address != *address);
        if keeps_keys {
            address.direct_addresses = new_address.direct_addresses;
        } else {
            *address = new_address;
        }

        let kept = keep_proven_group(&known.record, known.group.clone());

        if keeps_keys {
            prop_assert_eq!(kept.map_err(fail)?, known.group);
        } else {
            prop_assert!(is_unproven(&kept), "{:?}", kept);
        }
    }

    #[test]
    fn test_keep_proven_group_property_an_unproven_term_is_refused(
        addresses in (any_peer_address(), any_peer_address()),
        term_number in 1..LAST_TERM,
        flaw in any_term_flaw(),
    ) {
        let mut known = build_group(
            addresses, DeviceRole::Client, term_number,
        )?;
        let stranger = DeviceIdentity::generate().map_err(fail)?;
        let server_id = known.group.members[0].membership.server_id.clone();
        if let Some(term) = known.group.term.as_mut() {
            match flaw {
                TermFlaw::ClaimedByAStranger => {
                    *term = sign_server_term(
                        &stranger, term_number, server_id,
                    );
                }
                TermFlaw::ClaimedByAnotherMember => {
                    *term = sign_server_term(
                        &known.backup_host, term_number, server_id,
                    );
                }
                TermFlaw::WithAnotherNumber => term.number += 1,
                TermFlaw::WithoutSignature => term.signature = Vec::new(),
            }
        }

        let outcome = keep_proven_group(&known.record, known.group);

        prop_assert!(is_unproven(&outcome), "{:?}", outcome);
    }

    #[test]
    fn test_keep_proven_group_property_a_removed_leader_leads_nobody(
        addresses in (any_peer_address(), any_peer_address()),
        term_number in 1..LAST_TERM,
    ) {
        let mut known = build_group(
            addresses, DeviceRole::Client, term_number,
        )?;
        let is_founder_leading = known
            .group
            .members[0]
            .membership
            .device_id == known.founder.device_id();
        prop_assert!(is_founder_leading);
        known.record.remove(&known.founder.device_id());

        let outcome = keep_proven_group(&known.record, known.group);

        prop_assert!(is_unproven(&outcome), "{:?}", outcome);
    }
}
