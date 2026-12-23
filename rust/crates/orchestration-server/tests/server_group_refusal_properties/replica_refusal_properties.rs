use orchestration_server::{ServerError, StoredState};
use proptest::prelude::*;

use crate::replica_tests::{fetch_active_state, install_state};
use crate::server_group_fixtures::{copy_to_backup, start_group};
use crate::test_client::block_on;

const REPLICA_CASES: u32 = 6;
const MOST_NEWER_REVISIONS: u64 = 1_000;
const FORGED_EVENT_PATTERN: &str = "[a-z]{1,20}";
const REFUSED_COPY_START: &str = "the copy was refused: ";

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
    fn test_verify_replica_property_a_forged_audit_entry_is_refused(
        newer_revisions in 1..=MOST_NEWER_REVISIONS,
        forged_event in FORGED_EVENT_PATTERN,
    ) {
        let refusal = install_changed_copy(newer_revisions, |offered| {
            let mut forged_entries = offered.audit_log.clone();
            for entry in &mut forged_entries {
                entry.event.clone_from(&forged_event);
            }
            offered.audit_log.append(&mut forged_entries);
        })?;

        let is_refused_copy = matches!(
            refusal,
            ServerError::Conflict(ref reason)
                if reason.starts_with(REFUSED_COPY_START)
        );
        prop_assert!(is_refused_copy, "{refusal:?}");
    }

    #[test]
    fn test_verify_replica_property_no_audit_signer_is_ever_dropped(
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
}
