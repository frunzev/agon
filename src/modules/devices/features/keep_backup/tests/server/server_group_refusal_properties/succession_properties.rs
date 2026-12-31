use std::collections::BTreeSet;
use std::mem;
use std::ops::Range;

use agon_modules::devices::{DeviceRole, StoredState};
use agon_shared::answering::ServerError;
use axum::http::StatusCode;
use proptest::prelude::*;
use proptest::sample::{Index, subsequence};

use crate::support::server_properties::fixtures::{
    identity_from_seed, pair_device,
};
use crate::support::server_properties::removal_fixtures::revoke;
use crate::support::server_properties::server_group_fixtures::{
    GroupFixture, copy_to_backup, fetch_replica_bytes, join_group, member_for,
    start_group, term_for,
};
use crate::support::server_properties::test_client::{TestServer, block_on};

const SUCCESSION_CASES: u32 = 4;
const OTHER_SEEDS: Range<u8> = 60..64;
const MOST_REVOKED: usize = 4;
const SUCCESSOR_TERM_NUMBER: u64 = 2;
const WHOLE_STATE_REVISION: u64 = 0;
const RETURNING_DEVICE_REFUSAL: &str =
    "the copy was refused: it brings back a removed device";
const CHANGED_SIGNER_REFUSAL: &str =
    "the copy was refused: the copy drops an audit signer";

fn start_group_with_other_devices() -> Result<GroupFixture, ServerError> {
    let fixture = block_on(start_group());
    for seed in OTHER_SEEDS {
        let name = format!("other-mac-{seed}");
        block_on(pair_device(
            &fixture.active,
            &fixture.account,
            &identity_from_seed(seed),
            &name,
            DeviceRole::Client,
        ));
    }
    block_on(copy_to_backup(&fixture))?;
    Ok(fixture)
}

fn hand_over_an_old_copy(
    fixture: &GroupFixture,
) -> Result<Vec<u8>, ServerError> {
    let successor = &fixture.backup;
    let term =
        term_for(&fixture.backup_device, successor, SUCCESSOR_TERM_NUMBER);
    successor.server.take_over(&term)?;
    fixture.active.server.step_down()?;
    Ok(block_on(fetch_replica_bytes(
        successor,
        &fixture.account.owner,
        WHOLE_STATE_REVISION,
    )))
}

fn install_on_the_former(
    fixture: &GroupFixture,
    copy: &[u8],
) -> Result<(), ServerError> {
    fixture
        .active
        .server
        .install_replica(
            copy,
            &fixture.backup.server.device_id(),
            &fixture.trust,
        )
        .map(|_learned| ())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(SUCCESSION_CASES))]

    #[test]
    fn test_keeps_audit_signers_property_a_late_backup_locks_nobody_out(
        late_seeds in subsequence(
            OTHER_SEEDS.collect::<Vec<u8>>(),
            1..=OTHER_SEEDS.len(),
        ),
    ) {
        let fixture = start_group_with_other_devices()?;
        for seed in &late_seeds {
            let device = identity_from_seed(*seed);
            let late_backup = TestServer::start();
            let joined_at = fixture.active.now();
            let member = member_for(&device, &late_backup, *seed, joined_at);
            let joining = join_group(&fixture.active, &device, member);
            prop_assert_eq!(block_on(joining).status, StatusCode::OK);
        }
        let old_copy = hand_over_an_old_copy(&fixture)?;

        install_on_the_former(&fixture, &old_copy)?;

        let mut former = fixture.active.server.snapshot_state()?;
        let left_out = mem::take(&mut former.left_out_entries);
        prop_assert_eq!(left_out.len(), late_seeds.len());
        prop_assert_eq!(former, fixture.backup.server.snapshot_state()?);
    }

    #[test]
    fn test_keeps_audit_signers_property_no_known_signer_changes_its_key(
        changed_signer in any::<Index>(),
        changed_byte in any::<Index>(),
    ) {
        let fixture = start_group_with_other_devices()?;
        let old_copy = hand_over_an_old_copy(&fixture)?;
        let mut forged: StoredState = serde_json::from_slice(&old_copy)?;
        let signers = &mut forged.server_group.audit_signers;
        let mut keys: Vec<&mut Vec<u8>> = signers.values_mut().collect();
        let changed_key = changed_signer.get_mut(&mut keys);
        *changed_byte.get_mut(changed_key.as_mut_slice()) ^= 1;
        let forged_copy = serde_json::to_vec(&forged)?;

        let installed = install_on_the_former(&fixture, &forged_copy);

        let expected =
            ServerError::Conflict(CHANGED_SIGNER_REFUSAL.to_owned());
        prop_assert_eq!(installed, Err(expected));
    }

    #[test]
    fn test_learn_from_copy_property_an_old_copy_undoes_no_revocation(
        revoked_seeds in subsequence(
            OTHER_SEEDS.collect::<Vec<u8>>(),
            1..=MOST_REVOKED,
        ),
    ) {
        let fixture = start_group_with_other_devices()?;
        for seed in &revoked_seeds {
            block_on(revoke(&fixture.active, &fixture.account, *seed));
        }
        let old_copy = hand_over_an_old_copy(&fixture)?;
        let former = &fixture.active.server;
        let state_before = former.snapshot_state()?;

        let installed = install_on_the_former(&fixture, &old_copy);

        let expected =
            ServerError::Conflict(RETURNING_DEVICE_REFUSAL.to_owned());
        prop_assert_eq!(installed, Err(expected));
        prop_assert_eq!(former.snapshot_state()?, state_before);
    }

    #[test]
    fn test_find_returning_devices_property_names_every_missed_revocation(
        revoked_seeds in subsequence(
            OTHER_SEEDS.collect::<Vec<u8>>(),
            0..=MOST_REVOKED,
        ),
    ) {
        let fixture = start_group_with_other_devices()?;
        let mut revoked_ids = BTreeSet::new();
        for seed in &revoked_seeds {
            block_on(revoke(&fixture.active, &fixture.account, *seed));
            revoked_ids.insert(identity_from_seed(*seed).device_id());
        }
        let old_copy = hand_over_an_old_copy(&fixture)?;

        let former = &fixture.active.server;
        let returning =
            former.find_returning_devices(&old_copy, &fixture.trust)?;

        let returning_ids: BTreeSet<_> = returning.into_iter().collect();
        prop_assert_eq!(returning_ids, revoked_ids);
    }
}
