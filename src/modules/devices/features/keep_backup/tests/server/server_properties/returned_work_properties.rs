use std::collections::BTreeMap;

use agon_modules::agents::Rule;
use agon_modules::devices::{
    ReturnWorkAnswer, ReturnWorkRequest, ReturnedEntry,
    SERVER_GROUP_RETURNED_WORK, SeparateWork,
};
use agon_shared::changes::Change;
use agon_shared::encryption::ItemProof;
use axum::http::StatusCode;
use chrono::DateTime;
use proptest::collection::vec;
use proptest::prelude::*;

use crate::keep_backup::server::server_properties::returned_work_support::{
    find_separate_work, read_rules, return_work, rule_id_at, take_over,
    write_rules,
};
use crate::support::entity_strategies::sample_rule;
use crate::support::server_properties::device_role_fixtures::read_state;
use crate::support::server_properties::server_group_fixtures::{
    FOUNDING_TERM_NUMBER, start_group,
};
use crate::support::server_properties::test_client::block_on;

const RETURN_CASES: u32 = 24;
const MOST_RULES: usize = 7;

#[derive(Clone, Copy, Debug)]
struct RuleHistory {
    before: Option<u8>,
    here: Option<u8>,
    there: Option<u8>,
}

fn any_details() -> impl Strategy<Value = Option<u8>> {
    prop_oneof![1 => Just(None), 4 => (0_u8..3).prop_map(Some)]
}

fn any_history() -> impl Strategy<Value = RuleHistory> {
    (any_details(), any_details(), any_details()).prop_map(
        |(before, here, there)| RuleHistory {
            before,
            here,
            there,
        },
    )
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(RETURN_CASES))]

    #[test]
    fn test_return_work_property_nothing_changed_on_one_server_is_lost(
        histories in vec(any_history(), 1..=MOST_RULES),
    ) {
        let fixture = block_on(start_group());
        write_rules(
            &fixture.active, &fixture, histories.iter().map(|rule| rule.before),
        )?;
        take_over(&fixture)?;
        write_rules(
            &fixture.active, &fixture, histories.iter().map(|rule| rule.here),
        )?;
        write_rules(
            &fixture.backup, &fixture, histories.iter().map(|rule| rule.there),
        )?;
        fixture.active.server.step_down()?;

        let work = find_separate_work(&fixture)?;
        let set_aside = work.set_aside;
        let answer = return_work(&fixture, work);

        let mut expected = BTreeMap::new();
        let mut expected_set_aside = 0;
        for (position, rule) in histories.iter().enumerate() {
            let is_unchanged_here =
                rule.here.is_none() || rule.here == rule.before;
            let is_unchanged_there = rule.there == rule.before;
            let is_taken = !is_unchanged_here && is_unchanged_there;
            let kept = if is_taken { rule.here } else { rule.there };
            let is_same = rule.here == rule.there;
            if !is_unchanged_here && !is_unchanged_there && !is_same {
                expected_set_aside += 1;
            }
            if let Some(details) = kept {
                expected.insert(rule_id_at(position), details.to_string());
            }
        }
        prop_assert_eq!(answer.status, StatusCode::OK);
        prop_assert_eq!(read_rules(&read_state(&fixture.backup)), expected);
        prop_assert_eq!(set_aside, expected_set_aside);
    }

    #[test]
    fn test_return_work_property_work_is_handed_over_only_once(
        histories in vec(any_history(), 1..=MOST_RULES),
        later in vec(any_details(), MOST_RULES),
    ) {
        let fixture = block_on(start_group());
        take_over(&fixture)?;
        write_rules(
            &fixture.active, &fixture, histories.iter().map(|rule| rule.here),
        )?;
        fixture.active.server.step_down()?;
        let work = find_separate_work(&fixture)?;
        let first = return_work(&fixture, work.clone());
        write_rules(&fixture.backup, &fixture, later.iter().copied())?;
        let held = read_rules(&read_state(&fixture.backup));

        let second = return_work(&fixture, work);

        prop_assert_eq!(first.status, StatusCode::OK);
        prop_assert_eq!(second.status, StatusCode::CONFLICT);
        prop_assert_eq!(read_rules(&read_state(&fixture.backup)), held);
        prop_assert!(!find_separate_work(&fixture)?.has_known_start);
    }

    #[test]
    fn test_return_work_property_only_the_former_server_hands_over(
        details in any::<u8>(),
        other_term in any::<u64>(),
    ) {
        prop_assume!(other_term != FOUNDING_TERM_NUMBER);
        let fixture = block_on(start_group());
        take_over(&fixture)?;
        let entry = ReturnedEntry::Rule(Box::new(
            sample_rule(&details.to_string()),
        ));
        let request_for = |left_term| ReturnWorkRequest {
            left_term,
            entries: vec![entry.clone()],
            left_behind: 0,
            is_last: true,
        };

        let from_another = block_on(fixture.backup.post(
            &fixture.backup_device,
            SERVER_GROUP_RETURNED_WORK,
            &request_for(FOUNDING_TERM_NUMBER),
        ));
        let of_another_term = block_on(fixture.backup.post(
            &fixture.account.owner,
            SERVER_GROUP_RETURNED_WORK,
            &request_for(other_term),
        ));

        prop_assert_eq!(from_another.status, StatusCode::CONFLICT);
        prop_assert_eq!(of_another_term.status, StatusCode::CONFLICT);
        prop_assert!(read_state(&fixture.backup).rules.is_empty());
    }

    #[test]
    fn test_return_work_property_a_revoked_signer_brings_nothing(
        is_revoked in any::<bool>(),
        details in any::<u8>(),
    ) {
        let fixture = block_on(start_group());
        take_over(&fixture)?;
        let signer_id = fixture.backup_device.device_id();
        fixture.backup.server.apply(&signer_id, |state, _now| {
            if let Some(signer) = state.devices.get_mut(&signer_id) {
                signer.revoked = is_revoked;
            }
            Ok(Change::saved_without_record(()))
        })?;
        let proof = ItemProof {
            signed_by: signer_id.clone(),
            signed_at: DateTime::UNIX_EPOCH,
            signature: Vec::new(),
        };
        let signed = Rule {
            proof: Some(proof),
            ..sample_rule(&details.to_string())
        };
        let work = SeparateWork {
            left_term: FOUNDING_TERM_NUMBER,
            has_known_start: true,
            entries: vec![ReturnedEntry::Rule(Box::new(signed))],
            set_aside: 0,
        };

        let answer: ReturnWorkAnswer = return_work(&fixture, work).json();

        prop_assert_eq!(answer.refused, usize::from(is_revoked));
        let held_count = read_state(&fixture.backup).rules.len();
        prop_assert_eq!(held_count, usize::from(!is_revoked));
    }
}
