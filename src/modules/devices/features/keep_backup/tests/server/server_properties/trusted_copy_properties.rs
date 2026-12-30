use agon_modules::devices::{
    Device, DeviceRole, GrantedDevice, Server, StoredState, TrustRecord,
    sign_device_grant,
};
use agon_shared::answering::ServerError;
use agon_shared::ids::DeviceId;
use proptest::collection::vec;
use proptest::prelude::*;
use tempfile::TempDir;

use crate::keep_backup::server::server_properties::replica_tests::{
    fetch_active_state, install_state,
};
use crate::server::server_properties::grant_samples::STRANGER_SEED;
use crate::support::server_properties::device_role_fixtures::{
    device_role, read_device, read_state,
};
use crate::support::server_properties::fixtures::{
    identity_from_seed, pair_device,
};
use crate::support::server_properties::removal_fixtures::revoke;
use crate::support::server_properties::server_group_fixtures::{
    BACKUP_SEED, GroupFixture, start_group,
};
use crate::support::server_properties::test_client::block_on;

const COPY_CASES: u32 = 8;
const FIRST_MEMBER_SEED: u8 = 50;
const MOST_MEMBERS: usize = 4;
const STATE_FILE_NAME: &str = "state.json";
const UNTRUSTED_HOST: &str =
    "the copy was refused: an app server runs on an untrusted device";
const RETURNED_DEVICE: &str =
    "the copy was refused: it brings back a removed device";

#[derive(Clone, Copy, Debug)]
enum HostFlaw {
    NobodyLetItIn,
    AnotherAccountLetItIn,
    WasRemoved,
    RunsAgentsOnly,
}

fn any_host_flaw() -> impl Strategy<Value = HostFlaw> {
    prop_oneof![
        Just(HostFlaw::NobodyLetItIn),
        Just(HostFlaw::AnotherAccountLetItIn),
        Just(HostFlaw::WasRemoved),
        Just(HostFlaw::RunsAgentsOnly),
    ]
}

fn spoil(device: &mut Device, flaw: HostFlaw, account_owner: u8) {
    let stranger = identity_from_seed(STRANGER_SEED);
    let owner = identity_from_seed(account_owner);
    let granted_at = device.paired_at;
    match flaw {
        HostFlaw::NobodyLetItIn => device.grant = None,
        HostFlaw::AnotherAccountLetItIn => {
            let granted_device = GrantedDevice::from(&*device);
            let grant =
                sign_device_grant(&stranger, &granted_device, granted_at);
            device.grant = Some(grant);
        }
        HostFlaw::WasRemoved => device.revoked = true,
        HostFlaw::RunsAgentsOnly => {
            device.role = DeviceRole::Runner;
            let granted_device = GrantedDevice::from(&*device);
            let grant = sign_device_grant(&owner, &granted_device, granted_at);
            device.grant = Some(grant);
        }
    }
}

fn pair_members(fixture: &GroupFixture, roles: &[DeviceRole]) -> Vec<Device> {
    let mut members = Vec::new();
    for (seed, role) in (FIRST_MEMBER_SEED..).zip(roles) {
        let member = block_on(pair_device(
            &fixture.active,
            &fixture.account,
            &identity_from_seed(seed),
            "member",
            *role,
        ));
        members.push(member);
    }
    members
}

fn begin_elsewhere() -> TrustRecord {
    let fixture = block_on(start_group());
    let stranger = identity_from_seed(STRANGER_SEED);
    let owner_id = fixture.account.owner.device_id();
    let mut founder = read_device(&fixture.active, &owner_id);
    let keys = stranger.public_identity();
    founder.id = keys.device_id;
    founder.signing_public_key = keys.signing_public_key;
    founder.sealing_public_key = keys.sealing_public_key;
    let granted_device = GrantedDevice::from(&founder);
    let grant =
        sign_device_grant(&stranger, &granted_device, founder.paired_at);
    founder.grant = Some(grant);
    TrustRecord::begin_with(&founder).expect("a founder begins a record")
}

fn device_in<'state>(
    state: &'state mut StoredState,
    device_id: &DeviceId,
) -> &'state mut Device {
    state.devices.get_mut(device_id).expect("a known device")
}

fn conflict(reason: &str) -> Result<(), ServerError> {
    Err(ServerError::Conflict(reason.to_owned()))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(COPY_CASES))]

    #[test]
    fn test_install_replica_property_every_server_needs_a_trusted_device(
        flaw in any_host_flaw(),
    ) {
        let fixture = block_on(start_group());
        let backup_id = fixture.backup_device.device_id();
        let before = read_state(&fixture.backup);
        let mut offered = fetch_active_state(&fixture);
        let hosting_device = device_in(&mut offered, &backup_id);
        spoil(hosting_device, flaw, crate::support::server_properties::fixtures::OWNER_SEED);

        let installed = install_state(&fixture, &offered);

        prop_assert_eq!(installed, conflict(UNTRUSTED_HOST));
        prop_assert_eq!(read_state(&fixture.backup), before);
    }

    #[test]
    fn test_install_replica_property_another_accounts_copy_is_refused(
        roles in vec(device_role(), 0..MOST_MEMBERS),
    ) {
        let mut fixture = block_on(start_group());
        pair_members(&fixture, &roles);
        let before = read_state(&fixture.backup);
        let offered = fetch_active_state(&fixture);
        fixture.trust = begin_elsewhere();

        let installed = install_state(&fixture, &offered);

        prop_assert_eq!(installed, conflict(UNTRUSTED_HOST));
        prop_assert_eq!(read_state(&fixture.backup), before);
    }

    #[test]
    fn test_install_replica_property_a_removed_leader_is_refused(
        is_removal_shown in any::<bool>(),
    ) {
        let mut fixture = block_on(start_group());
        let owner_id = fixture.account.owner.device_id();
        let before = read_state(&fixture.backup);
        let mut offered = fetch_active_state(&fixture);
        let mut leader = device_in(&mut offered, &owner_id).clone();
        leader.revoked = true;
        fixture.trust.keep_proven(vec![leader]);
        device_in(&mut offered, &owner_id).revoked = is_removal_shown;

        let installed = install_state(&fixture, &offered);

        prop_assert!(matches!(installed, Err(ServerError::Conflict(_))));
        prop_assert_eq!(read_state(&fixture.backup), before);
    }

    #[test]
    fn test_install_replica_property_a_removed_device_never_comes_back(
        roles in vec(device_role(), 1..MOST_MEMBERS),
        is_proven in any::<bool>(),
    ) {
        let mut fixture = block_on(start_group());
        let members = pair_members(&fixture, &roles);
        block_on(revoke(
            &fixture.active, &fixture.account, FIRST_MEMBER_SEED,
        ));
        let honest = fetch_active_state(&fixture);
        let listed = honest.devices.values().cloned().collect();
        fixture.trust.keep_proven(listed);
        let mut offered = honest.clone();
        let returned = device_in(&mut offered, &members[0].id);
        returned.revoked = false;
        if !is_proven {
            returned.grant = None;
        }

        let refused = install_state(&fixture, &offered);
        let accepted = install_state(&fixture, &honest);

        prop_assert_eq!(refused, conflict(RETURNED_DEVICE));
        prop_assert_eq!(accepted, Ok(()));
    }

    #[test]
    fn test_install_replica_property_teaches_who_is_trusted(
        roles in vec(device_role(), 0..MOST_MEMBERS),
    ) {
        let fixture = block_on(start_group());
        let members = pair_members(&fixture, &roles);
        let offered = serde_json::to_vec(&fetch_active_state(&fixture))?;

        let learned = fixture.backup.server.install_replica(
            &offered, &fixture.active.server.device_id(), &fixture.trust,
        )?;

        let backup_id = identity_from_seed(BACKUP_SEED).device_id();
        prop_assert!(learned.is_trusted_client(&backup_id));
        for member in members {
            let is_client = member.role != DeviceRole::Runner;
            prop_assert_eq!(learned.is_trusted_client(&member.id), is_client);
        }
    }

    #[test]
    fn test_seed_replica_property_an_untrusted_copy_writes_nothing(
        flaw in any_host_flaw(),
    ) {
        let fixture = block_on(start_group());
        let mut offered = fetch_active_state(&fixture);
        let backup_id = fixture.backup_device.device_id();
        let hosting_device = device_in(&mut offered, &backup_id);
        spoil(hosting_device, flaw, crate::support::server_properties::fixtures::OWNER_SEED);
        let directory = TempDir::new()?;

        let seeded = Server::seed_replica(
            directory.path(),
            &serde_json::to_vec(&offered)?,
            &fixture.active.server.device_id(),
            &fixture.trust,
        );

        prop_assert_eq!(seeded.map(|_learned| ()), conflict(UNTRUSTED_HOST));
        let state_file = directory.path().join(STATE_FILE_NAME);
        prop_assert!(!state_file.exists());
    }
}
