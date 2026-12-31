use std::slice::from_ref;

use agon_modules::devices::{
    DEVICES, Device, DeviceRole, GrantedDevice, PAIR_AGAIN_REFUSAL, Server,
    StoredState, list_known_callers, sign_device_grant, sign_peer_address,
};
use agon_modules::workspaces::WORKSPACES;
use agon_shared::encryption::DeviceIdentity;
use axum::http::StatusCode;
use chrono::{DateTime, TimeDelta, Utc};
use proptest::prelude::*;

use crate::keep_backup::server::server_properties::replica_tests::{
    fetch_active_state, install_state,
};
use crate::server::server_properties::grant_samples::STRANGER_SEED;
use crate::support::server_properties::device_role_fixtures::{
    change_role, device_role, read_device, read_state,
};
use crate::support::server_properties::fixtures::{
    identity_from_seed, link_address_of, pair_device,
};
use crate::support::server_properties::removal_fixtures::revoke;
use crate::support::server_properties::server_group_fixtures::{
    FOUNDING_TERM_NUMBER, GroupFixture, copy_to_backup, start_group, term_for,
};
use crate::support::server_properties::test_client::{TestServer, block_on};

const JUDGED_CASES: u32 = 8;
const MEMBER_SEED: u8 = 50;
const PHONE_SEED: u8 = 51;
const SECOND_STRANGER_SEED: u8 = 92;
const READ_ROUTES: [&str; 2] = [DEVICES, WORKSPACES];
const ALL_ANSWERED: [StatusCode; 2] = [StatusCode::OK; 2];

#[derive(Clone, Copy, Debug)]
enum MadeUpApproval {
    Nothing,
    NamesTheOwner,
    SignedByItself,
    SignedByAnotherStranger,
    CopiedFromTheOwner,
}

fn any_made_up_approval() -> impl Strategy<Value = MadeUpApproval> {
    prop_oneof![
        Just(MadeUpApproval::Nothing),
        Just(MadeUpApproval::NamesTheOwner),
        Just(MadeUpApproval::SignedByItself),
        Just(MadeUpApproval::SignedByAnotherStranger),
        Just(MadeUpApproval::CopiedFromTheOwner),
    ]
}

fn make_up_device(
    stranger: &DeviceIdentity,
    role: DeviceRole,
    approval: MadeUpApproval,
    owner: &Device,
) -> Device {
    let keys = stranger.public_identity();
    let address = sign_peer_address(
        stranger,
        &link_address_of(stranger),
        owner.paired_at,
    );
    let mut made_up = Device {
        id: keys.device_id,
        name: "ghost".to_owned(),
        role,
        signing_public_key: keys.signing_public_key,
        sealing_public_key: keys.sealing_public_key,
        approved_by: None,
        grant: None,
        peer_address: Some(address),
        ..owner.clone()
    };
    let sign_with = |approver: &DeviceIdentity, device: &Device| {
        let granted = GrantedDevice::from(device);
        Some(sign_device_grant(approver, &granted, owner.paired_at))
    };
    match approval {
        MadeUpApproval::Nothing => {}
        MadeUpApproval::NamesTheOwner => {
            made_up.approved_by = Some(owner.id.clone());
        }
        MadeUpApproval::SignedByItself => {
            made_up.grant = sign_with(stranger, &made_up);
        }
        MadeUpApproval::SignedByAnotherStranger => {
            let other = identity_from_seed(SECOND_STRANGER_SEED);
            made_up.approved_by = Some(owner.id.clone());
            made_up.grant = sign_with(&other, &made_up);
        }
        MadeUpApproval::CopiedFromTheOwner => {
            made_up.grant.clone_from(&owner.grant);
        }
    }
    made_up
}

fn let_backup_take_over(fixture: &GroupFixture) -> Result<(), TestCaseError> {
    let next_number = FOUNDING_TERM_NUMBER + 1;
    let term = term_for(&fixture.backup_device, &fixture.backup, next_number);
    fixture.backup.server.take_over(&term)?;
    Ok(())
}

fn pair_member(fixture: &GroupFixture, seed: u8, role: DeviceRole) -> Device {
    block_on(pair_device(
        &fixture.active,
        &fixture.account,
        &identity_from_seed(seed),
        "member",
        role,
    ))
}

fn read_statuses(
    test: &TestServer,
    device: &DeviceIdentity,
) -> Vec<StatusCode> {
    let mut statuses = Vec::new();
    for route in READ_ROUTES {
        statuses.push(block_on(test.get(device, route)).status);
    }
    statuses
}

fn is_known_caller(test: &TestServer, device: &DeviceIdentity) -> bool {
    let callers = list_known_callers(&read_state(test), test.now());
    callers.addresses.contains(&link_address_of(device))
}

fn publish_at(
    state: &mut StoredState,
    device: &DeviceIdentity,
    moment: DateTime<Utc>,
) {
    let listed = state.devices.get_mut(&device.device_id());
    if let Some(listed) = listed {
        let signed =
            sign_peer_address(device, &link_address_of(device), moment);
        listed.peer_address = Some(signed);
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(JUDGED_CASES))]

    #[test]
    fn test_judge_copied_property_a_made_up_device_gets_nothing(
        approval in any_made_up_approval(),
        made_up_role in device_role(),
        member_role in device_role(),
        is_listed_under_the_owners_name in any::<bool>(),
    ) {
        let fixture = block_on(start_group());
        let member = identity_from_seed(MEMBER_SEED);
        pair_member(&fixture, MEMBER_SEED, member_role);
        let stranger = identity_from_seed(STRANGER_SEED);
        let owner =
            read_device(&fixture.active, &fixture.account.owner.device_id());
        let mut made_up =
            make_up_device(&stranger, made_up_role, approval, &owner);
        if is_listed_under_the_owners_name {
            made_up.id = owner.id.clone();
        }
        let mut offered = fetch_active_state(&fixture);
        offered.devices.insert(stranger.device_id(), made_up);

        install_state(&fixture, &offered)?;
        let_backup_take_over(&fixture)?;

        for status in read_statuses(&fixture.backup, &stranger) {
            prop_assert!(!status.is_success(), "{status}");
        }
        prop_assert!(!is_known_caller(&fixture.backup, &stranger));
        let member_statuses = read_statuses(&fixture.backup, &member);
        prop_assert_eq!(member_statuses, ALL_ANSWERED);
        let owner = &fixture.account.owner;
        prop_assert_eq!(read_statuses(&fixture.backup, owner), ALL_ANSWERED);
    }

    #[test]
    fn test_judge_copied_property_a_role_nobody_gave_is_taken_back(
        given_role in device_role(),
        claimed_role in device_role(),
        is_known_already in any::<bool>(),
    ) {
        let mut fixture = block_on(start_group());
        let member = pair_member(&fixture, MEMBER_SEED, given_role);
        let mut offered = fetch_active_state(&fixture);
        if is_known_already {
            fixture.trust.learn_grants(from_ref(&member));
        }
        if let Some(listed) = offered.devices.get_mut(&member.id) {
            listed.role = claimed_role;
        }

        install_state(&fixture, &offered)?;
        let_backup_take_over(&fixture)?;

        let kept = read_device(&fixture.backup, &member.id);
        if is_known_already || claimed_role == given_role {
            prop_assert_eq!(kept.role, given_role);
            prop_assert_eq!(kept.grant, member.grant);
        } else {
            prop_assert_eq!(kept.grant, None);
        }
    }

    #[test]
    fn test_judge_copied_property_an_older_role_locks_nobody_out(
        first_role in device_role(),
        next_role in device_role(),
    ) {
        let mut fixture = block_on(start_group());
        let member = pair_member(&fixture, MEMBER_SEED, first_role);
        let offered = fetch_active_state(&fixture);
        let changed = block_on(change_role(
            &fixture.active, &fixture.account.owner, &member.id, next_role,
        ));
        prop_assert_eq!(changed.status, StatusCode::OK);
        let listed = read_state(&fixture.active).devices.into_values();
        fixture.trust.keep_proven(listed.collect());

        install_state(&fixture, &offered)?;
        let_backup_take_over(&fixture)?;

        let kept = read_device(&fixture.backup, &member.id);
        prop_assert_eq!(kept.role, next_role);
        let member = identity_from_seed(MEMBER_SEED);
        prop_assert_eq!(read_statuses(&fixture.backup, &member), ALL_ANSWERED);
    }

    #[test]
    fn test_judge_copied_property_an_honest_copy_is_kept_as_it_is(
        roles in proptest::collection::vec(device_role(), 0..4),
        revokes_the_first in any::<bool>(),
        starts_anew in any::<bool>(),
    ) {
        let fixture = block_on(start_group());
        for (seed, role) in (MEMBER_SEED..).zip(&roles) {
            pair_member(&fixture, seed, *role);
        }
        if revokes_the_first && !roles.is_empty() {
            block_on(revoke(&fixture.active, &fixture.account, MEMBER_SEED));
        }

        if starts_anew {
            let bytes = serde_json::to_vec(&fetch_active_state(&fixture))?;
            Server::seed_replica(
                fixture.backup.directory.path(),
                &bytes,
                &fixture.active.server.device_id(),
                &fixture.trust,
            )?;
            let reopened = fixture.backup.restart();
            let listed = read_state(&fixture.active).devices;
            prop_assert_eq!(read_state(&reopened).devices, listed);
        } else {
            block_on(copy_to_backup(&fixture))?;
            let active = read_state(&fixture.active);
            prop_assert_eq!(read_state(&fixture.backup), active);
        }
    }

    #[test]
    fn test_judge_copied_property_who_a_removed_device_let_in_pairs_again(
        phone_role in device_role(),
        steps in 1_i64..1_000,
    ) {
        let fixture = block_on(start_group());
        let owner = &fixture.account.owner;
        let tablet = identity_from_seed(MEMBER_SEED);
        pair_member(&fixture, MEMBER_SEED, DeviceRole::Client);
        let phone = identity_from_seed(PHONE_SEED);
        let paired = pair_member(&fixture, PHONE_SEED, phone_role);
        block_on(revoke(&fixture.active, &fixture.account, MEMBER_SEED));
        let mut offered = fetch_active_state(&fixture);
        let granted_at = paired.paired_at + TimeDelta::seconds(steps);
        publish_at(&mut offered, &phone, granted_at);
        if let Some(listed) = offered.devices.get_mut(&paired.id) {
            let granted = GrantedDevice::from(&paired);
            let grant = sign_device_grant(&tablet, &granted, granted_at);
            listed.approved_by = Some(tablet.device_id());
            listed.grant = Some(grant);
        }

        install_state(&fixture, &offered)?;
        let_backup_take_over(&fixture)?;

        let refused = block_on(fixture.backup.get(&phone, DEVICES));
        prop_assert_eq!(refused.status, StatusCode::FORBIDDEN);
        prop_assert_eq!(refused.error_message(), PAIR_AGAIN_REFUSAL);
        prop_assert!(is_known_caller(&fixture.backup, &phone));
        prop_assert_eq!(read_statuses(&fixture.backup, owner), ALL_ANSWERED);
    }
}
