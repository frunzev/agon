use agon_modules::devices::{
    AuditEntry, MOST_MISSED_TERMS, StoredState, sign_server_term,
};
use agon_shared::answering::ServerError;
use proptest::prelude::*;

use crate::keep_backup::server::server_properties::replica_tests::{
    fetch_active_state, install_state,
};
use crate::support::server_properties::fixtures::{
    OWNER_SEED, identity_from_seed,
};
use crate::support::server_properties::server_group_fixtures::{
    copy_to_backup, start_group,
};
use crate::support::server_properties::test_client::block_on;

const REPLICA_CASES: u32 = 6;
const MOST_NEWER_REVISIONS: u64 = 1_000;
const MOST_TERMS_TOO_FAR: u64 = 1_000_000;
const REFUSED_COPY: &str = "the copy was refused: ";

fn install_changed_copy(
    newer_revisions: u64,
    change: impl FnOnce(&mut StoredState),
) -> Result<ServerError, TestCaseError> {
    let fixture = block_on(start_group());
    block_on(copy_to_backup(&fixture))?;
    let backup = &fixture.backup.server;
    let state_before = backup.snapshot_state()?;
    let mut offered = fetch_active_state(&fixture);
    offered.revision += newer_revisions;
    change(&mut offered);

    let installed = install_state(&fixture, &offered);

    prop_assert_eq!(backup.snapshot_state()?, state_before);
    installed
        .err()
        .ok_or_else(|| TestCaseError::fail("the copy was installed"))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(REPLICA_CASES))]

    #[test]
    fn test_check_group_property_a_copy_without_a_term_is_refused(
        newer_revisions in 1..=MOST_NEWER_REVISIONS,
    ) {
        let refusal = install_changed_copy(newer_revisions, |offered| {
            offered.server_group.term = None;
        })?;

        let expected =
            ServerError::Invalid("the copy has no server term".to_owned());
        prop_assert_eq!(refusal, expected);
    }

    #[test]
    fn test_check_group_property_the_terms_server_must_be_a_member(
        newer_revisions in 1..=MOST_NEWER_REVISIONS,
    ) {
        let refusal = install_changed_copy(newer_revisions, |offered| {
            let group = &mut offered.server_group;
            let active_server_id = group.active_server_id().cloned();
            group.members.retain(|member| {
                Some(&member.membership.server_id)
                    != active_server_id.as_ref()
            });
        })?;

        let expected = ServerError::Invalid(
            "the term's server is not a member".to_owned(),
        );
        prop_assert_eq!(refusal, expected);
    }

    #[test]
    fn test_verify_replica_property_an_impossible_term_is_refused(
        newer_revisions in 1..=MOST_NEWER_REVISIONS,
        terms_too_far in 1..=MOST_TERMS_TOO_FAR,
    ) {
        let owner = identity_from_seed(OWNER_SEED);
        let refusal = install_changed_copy(newer_revisions, |offered| {
            let group = &mut offered.server_group;
            let number =
                group.term_number() + MOST_MISSED_TERMS + terms_too_far;
            group.term = group.active_server_id().map(|server_id| {
                sign_server_term(&owner, number, server_id.clone())
            });
        })?;

        let expected = ServerError::Conflict(
            "the copy was refused: the copy claims an impossible term"
                .to_owned(),
        );
        prop_assert_eq!(refusal, expected);
    }

    #[test]
    fn test_verify_replica_property_a_broken_audit_chain_is_refused(
        newer_revisions in 1..=MOST_NEWER_REVISIONS,
        forged_event in "[a-z ]{1,40}",
    ) {
        let refusal = install_changed_copy(newer_revisions, |offered| {
            let last_entry = offered.audit_log.last().cloned();
            offered.audit_log.extend(last_entry.map(|entry| AuditEntry {
                event: forged_event,
                ..entry
            }));
        })?;

        let is_refused = matches!(
            &refusal,
            ServerError::Conflict(reason)
                if reason.starts_with(REFUSED_COPY)
        );
        prop_assert!(is_refused, "{:?}", refusal);
    }

    #[test]
    fn test_verify_replica_property_a_term_drops_no_audit_signer(
        newer_revisions in 1..=MOST_NEWER_REVISIONS,
        drops_first_signer in any::<bool>(),
    ) {
        let refusal = install_changed_copy(newer_revisions, |offered| {
            let signers = &mut offered.server_group.audit_signers;
            if drops_first_signer {
                signers.pop_first();
            } else {
                signers.pop_last();
            }
        })?;

        let expected = ServerError::Conflict(
            "the copy was refused: the copy drops an audit signer".to_owned(),
        );
        prop_assert_eq!(refusal, expected);
    }

    #[test]
    fn test_verify_replica_property_a_signer_keeps_its_own_name(
        newer_revisions in 1..=MOST_NEWER_REVISIONS,
        raises_the_term in any::<bool>(),
    ) {
        let owner = identity_from_seed(OWNER_SEED);
        let taken_name = identity_from_seed(!OWNER_SEED).device_id();
        let refusal = install_changed_copy(newer_revisions, |offered| {
            let group = &mut offered.server_group;
            let stolen = group.audit_signers.values().next().cloned();
            group.audit_signers.extend(stolen.map(|key| (taken_name, key)));
            if raises_the_term {
                let number = group.term_number() + 1;
                group.term = group.active_server_id().map(|server_id| {
                    sign_server_term(&owner, number, server_id.clone())
                });
            }
        })?;

        let expected = ServerError::Conflict(
            "the copy was refused: an audit signer goes by the name of \
             another"
                .to_owned(),
        );
        prop_assert_eq!(refusal, expected);
    }
}
