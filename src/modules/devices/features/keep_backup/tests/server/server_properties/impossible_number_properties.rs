use agon_modules::devices::{
    FIRST_IMPOSSIBLE_NUMBER, ServerStanding, StoredState, choose_term_after,
    restart_impossible_number,
};
use agon_shared::answering::ServerError;
use chrono::{DateTime, TimeDelta, Utc};
use proptest::collection::vec;
use proptest::prelude::*;

use crate::keep_backup::server::server_properties::replica_tests::{
    fetch_active_state, install_state,
};
use crate::support::server_properties::fixtures::create_project;
use crate::support::server_properties::server_group_fixtures::{
    FOUNDING_TERM_NUMBER, GroupFixture, start_group, term_for,
};
use crate::support::server_properties::test_client::block_on;

const NUMBER_CASES: u32 = 16;
const MOST_CHANGES: usize = 4;
const MOST_SEEN_TERMS: usize = 4;
const MOST_SECONDS: i64 = 4_000_000_000;

fn any_claimed_number() -> impl Strategy<Value = u64> {
    prop_oneof![
        1..=u64::MAX,
        FIRST_IMPOSSIBLE_NUMBER - 9..=FIRST_IMPOSSIBLE_NUMBER + 9,
        u64::MAX - 9..=u64::MAX,
    ]
}

fn any_moment() -> impl Strategy<Value = DateTime<Utc>> {
    (0..MOST_SECONDS).prop_map(|seconds| {
        DateTime::<Utc>::UNIX_EPOCH + TimeDelta::seconds(seconds)
    })
}

fn install_claims(
    fixture: &GroupFixture,
    term_number: u64,
    revision: u64,
    sequence: u64,
) -> Result<StoredState, ServerError> {
    let mut offered = fetch_active_state(fixture);
    let owner = &fixture.account.owner;
    offered.server_group.term =
        Some(term_for(owner, &fixture.active, term_number));
    offered.revision = revision;
    offered.latest_sequence = sequence;
    install_state(fixture, &offered)?;
    Ok(offered)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(NUMBER_CASES))]

    #[test]
    fn test_replace_leader_property_no_claimed_number_stops_the_next_leader(
        term_number in any_claimed_number(),
        revision in any_claimed_number(),
        sequence in any_claimed_number(),
        change_count in 1..=MOST_CHANGES,
    ) {
        let fixture = block_on(start_group());
        install_claims(&fixture, term_number, revision, sequence)?;
        let backup = &fixture.backup.server;
        let next_number = choose_term_after(
            &[term_number, FOUNDING_TERM_NUMBER],
            backup.now(),
        );
        let term =
            term_for(&fixture.backup_device, &fixture.backup, next_number);

        let owner_id = fixture.account.owner.device_id();
        backup.replace_leader(&term, &owner_id)?;

        prop_assert_eq!(backup.standing(), ServerStanding::Active);
        let mut before = backup.snapshot_state()?;
        for _ in 0..change_count {
            block_on(create_project(&fixture.backup, &fixture.account));
            let after = backup.snapshot_state()?;
            prop_assert!(after.revision > before.revision);
            prop_assert!(after.latest_sequence > before.latest_sequence);
            before = after;
        }
    }

    #[test]
    fn test_take_over_property_a_claim_is_outranked_or_its_leader_removed(
        term_number in FOUNDING_TERM_NUMBER + 1..=u64::MAX,
        lower_by in 1_u64..=u64::MAX,
    ) {
        let fixture = block_on(start_group());
        install_claims(&fixture, term_number, 1, 1)?;
        let backup = &fixture.backup.server;
        let lower_number = term_number.saturating_sub(lower_by);
        let lower =
            term_for(&fixture.backup_device, &fixture.backup, lower_number);

        let refused = backup.take_over(&lower);
        let own_id = fixture.backup_device.device_id();
        let refused_for_another = backup.replace_leader(&lower, &own_id);

        for outcome in [refused, refused_for_another] {
            prop_assert!(matches!(outcome, Err(ServerError::Conflict(_))));
        }
        prop_assert_eq!(backup.standing(), ServerStanding::Backup);
    }

    #[test]
    fn test_choose_term_after_property_every_possible_term_is_outranked(
        seen_terms in vec(any_claimed_number(), 0..MOST_SEEN_TERMS),
        now in any_moment(),
    ) {
        let chosen = choose_term_after(&seen_terms, now);

        let possible = seen_terms
            .iter()
            .filter(|number| **number < FIRST_IMPOSSIBLE_NUMBER);
        for number in possible {
            prop_assert!(chosen > *number);
        }
        prop_assert!(chosen <= FIRST_IMPOSSIBLE_NUMBER);
    }

    #[test]
    fn test_restart_impossible_number_property_a_later_restart_is_higher(
        first in any_claimed_number(),
        second in FIRST_IMPOSSIBLE_NUMBER..=u64::MAX,
        now in any_moment(),
        later_by in 1_i64..MOST_SECONDS,
        changes in 0_u64..1_000,
    ) {
        let restarted = restart_impossible_number(first, now);
        let later = now + TimeDelta::seconds(later_by);

        prop_assert!(restarted < FIRST_IMPOSSIBLE_NUMBER);
        if first < FIRST_IMPOSSIBLE_NUMBER {
            prop_assert_eq!(restarted, first);
        } else {
            let again = restart_impossible_number(second, later);
            prop_assert!(again >= restarted + changes);
        }
    }
}
