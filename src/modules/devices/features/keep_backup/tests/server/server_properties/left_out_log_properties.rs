use std::fs;

use agon_modules::devices::{
    AUDIT, AuditEntry, AuditView, StoredState, append_entry,
};
use agon_shared::answering::ServerError;
use agon_shared::encryption::DeviceIdentity;
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::Index;

use crate::keep_backup::server::server_properties::replica_tests::{
    fetch_active_state, install_state,
};
use crate::support::server_properties::deletion_fixtures::create_workspace;
use crate::support::server_properties::device_role_fixtures::read_state;
use crate::support::server_properties::fixtures::identity_from_seed;
use crate::support::server_properties::server_group_fixtures::{
    FOUNDING_TERM_NUMBER, GroupFixture, copy_to_backup, start_group, term_for,
};
use crate::support::server_properties::test_client::block_on;

const LOG_CASES: u32 = 10;
const MOST_CHANGES: usize = 4;
const MOST_REWRITES: usize = 3;
const FORGER_SEED: u8 = 93;
const SERVER_KEY_FILE: &str = "server-identity.key";
const REWRITTEN_LOG: &str =
    "the copy was refused: the copy rewrites the audit log";

#[derive(Clone, Debug)]
enum Rewrite {
    Empty,
    Drop(Index),
    Reword(Index),
    Swap(Index, Index),
}

fn any_rewrite() -> impl Strategy<Value = Rewrite> {
    let place = any::<Index>;
    prop_oneof![
        Just(Rewrite::Empty),
        place().prop_map(Rewrite::Drop),
        place().prop_map(Rewrite::Reword),
        (place(), place()).prop_map(|(one, other)| Rewrite::Swap(one, other)),
    ]
}

fn rewrite(log: &[AuditEntry], change: &Rewrite) -> Vec<AuditEntry> {
    let mut rewritten = log.to_vec();
    match change {
        Rewrite::Empty => rewritten.clear(),
        Rewrite::Drop(place) => {
            rewritten.remove(place.index(log.len()));
        }
        Rewrite::Reword(place) => {
            rewritten[place.index(log.len())].event.push_str(" once");
        }
        Rewrite::Swap(one, other) => {
            rewritten.swap(one.index(log.len()), other.index(log.len()));
        }
    }
    rewritten
}

fn sign_all_again(
    entries: &[AuditEntry],
    signer: &DeviceIdentity,
) -> Vec<AuditEntry> {
    let mut chain = Vec::new();
    for entry in entries {
        let event = entry.event.clone();
        let detail = entry.detail.clone();
        chain.push(append_entry(&chain, signer, event, detail, entry.at));
    }
    chain
}

fn read_server_identity(
    fixture: &GroupFixture,
) -> Result<DeviceIdentity, TestCaseError> {
    let folder = fixture.active.directory.path();
    let secret = fs::read(folder.join(SERVER_KEY_FILE))?;
    Ok(DeviceIdentity::from_secret_bytes(&secret)?)
}

fn start_with_log(names: usize) -> Result<GroupFixture, TestCaseError> {
    let fixture = block_on(start_group());
    for position in 0..names {
        let name = format!("place-{position}");
        let creating =
            create_workspace(&fixture.active, &fixture.account, &name);
        block_on(creating);
    }
    block_on(copy_to_backup(&fixture))?;
    Ok(fixture)
}

fn raise_term(fixture: &GroupFixture, offered: &mut StoredState, lead: usize) {
    let number = FOUNDING_TERM_NUMBER + 1 + lead as u64;
    offered.revision += 1;
    offered.server_group.term =
        Some(term_for(&fixture.account.owner, &fixture.active, number));
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(LOG_CASES))]

    #[test]
    fn test_accept_copy_property_no_entry_a_backup_held_ever_disappears(
        change_count in 1..=MOST_CHANGES,
        rewrites in vec(any_rewrite(), 1..=MOST_REWRITES),
    ) {
        let fixture = start_with_log(change_count)?;
        let signer = read_server_identity(&fixture)?;
        let mut held = read_state(&fixture.backup).audit_log;

        for (lead, change) in rewrites.iter().enumerate() {
            let mut offered = fetch_active_state(&fixture);
            let rewritten = rewrite(&offered.audit_log, change);
            offered.audit_log = sign_all_again(&rewritten, &signer);
            raise_term(&fixture, &mut offered, lead);
            install_state(&fixture, &offered)?;
            held.extend(offered.audit_log);
        }

        let kept = read_state(&fixture.backup);
        for entry in held {
            let is_kept = kept.audit_log.contains(&entry)
                || kept.left_out_entries.contains(&entry);
            prop_assert!(is_kept, "{} is gone", entry.event);
        }
    }

    #[test]
    fn test_accept_copy_property_an_honest_copy_leaves_nothing_out(
        change_count in 0..=MOST_CHANGES,
        later_count in 1..=MOST_CHANGES,
    ) {
        let fixture = start_with_log(change_count)?;
        for position in 0..later_count {
            let name = format!("later-{position}");
            let creating =
                create_workspace(&fixture.active, &fixture.account, &name);
            block_on(creating);
        }

        block_on(copy_to_backup(&fixture))?;

        let kept = read_state(&fixture.backup);
        prop_assert_eq!(kept.left_out_entries, Vec::new());
        prop_assert_eq!(kept.audit_log, read_state(&fixture.active).audit_log);
    }

    #[test]
    fn test_accept_copy_property_a_made_up_entry_is_not_taken_as_left_out(
        change_count in 1..=MOST_CHANGES,
        event in "[a-z]{1,12}",
        is_known_name_claimed in any::<bool>(),
    ) {
        let fixture = start_with_log(change_count)?;
        let forger = identity_from_seed(FORGER_SEED);
        let mut offered = fetch_active_state(&fixture);
        let now = fixture.active.now();
        let mut made_up =
            append_entry(&offered.audit_log, &forger, event, None, now);
        if is_known_name_claimed {
            made_up.device_id = fixture.active.server.device_id();
        }
        offered.left_out_entries.push(made_up);
        raise_term(&fixture, &mut offered, 0);

        install_state(&fixture, &offered)?;

        let kept = read_state(&fixture.backup);
        prop_assert_eq!(kept.left_out_entries, Vec::new());
    }

    #[test]
    fn test_accept_copy_property_nobody_signs_the_log_again_in_one_term(
        change_count in 1..=MOST_CHANGES,
        is_forger_listed in any::<bool>(),
    ) {
        let fixture = start_with_log(change_count)?;
        let before = read_state(&fixture.backup);
        let forger = identity_from_seed(FORGER_SEED);
        let mut offered = fetch_active_state(&fixture);
        offered.revision += 1;
        offered.audit_log = sign_all_again(&offered.audit_log, &forger);
        if is_forger_listed {
            let keys = forger.public_identity();
            offered
                .server_group
                .audit_signers
                .insert(keys.device_id, keys.signing_public_key);
        }

        let installed = install_state(&fixture, &offered);

        let refusal = ServerError::Conflict(REWRITTEN_LOG.to_owned());
        prop_assert_eq!(installed, Err(refusal));
        prop_assert_eq!(read_state(&fixture.backup), before);
    }

    #[test]
    fn test_show_audit_log_property_shows_what_was_left_out(
        change_count in 1..=MOST_CHANGES,
        change in any_rewrite(),
    ) {
        let fixture = start_with_log(change_count)?;
        let signer = read_server_identity(&fixture)?;
        let mut offered = fetch_active_state(&fixture);
        let rewritten = rewrite(&offered.audit_log, &change);
        offered.audit_log = sign_all_again(&rewritten, &signer);
        raise_term(&fixture, &mut offered, 0);
        install_state(&fixture, &offered)?;
        let next_number = FOUNDING_TERM_NUMBER + 2;
        let term =
            term_for(&fixture.backup_device, &fixture.backup, next_number);

        fixture.backup.server.take_over(&term)?;

        let shown: AuditView =
            block_on(fixture.backup.get(&fixture.account.owner, AUDIT)).json();
        let kept = read_state(&fixture.backup).left_out_entries;
        let mut hashes = Vec::new();
        for entry in &shown.left_out {
            hashes.push(entry.hash.clone());
        }
        let expected: Vec<String> =
            kept.into_iter().map(|entry| entry.hash).collect();
        prop_assert_eq!(hashes, expected);
        prop_assert!(shown.intact);
    }
}
