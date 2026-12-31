use agon_shared::answering::ServerError;
use agon_shared::encryption::device_id_for;
use agon_shared::ids::DeviceId;

use super::copy_trust::learn_from_copy;
use crate::devices::shared::{
    ServerTerm, StoredState, TrustRecord, check_group, has_only_sealed_since,
    may_follow_term, verify_chain_suffix,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TermComparison {
    First,
    Same,
    Higher,
    Lower,
}

pub fn verify_replica(
    current: &StoredState,
    offered: &StoredState,
    source_server_id: &DeviceId,
    trust: &TrustRecord,
) -> Result<TrustRecord, ServerError> {
    let offered_term = check_group(offered)?;
    if &offered_term.server_id != source_server_id {
        return Err(refuse("the copy does not come from its term's server"));
    }
    let followed_term = current
        .server_group
        .term
        .as_ref()
        .filter(|term| !replaces_removed_leader(term, offered, trust));
    if let Some(current_term) = followed_term
        && !may_follow_term(current_term.number, offered_term.number)
    {
        return Err(refuse("the copy claims an impossible term"));
    }
    let learned = learn_from_copy(current, offered, trust)?;
    let comparison = compare_terms(offered_term, followed_term);
    keeps_audit_signers(current, offered, comparison)?;

    let signers = &offered.server_group.audit_signers;
    let verified_length = match comparison {
        TermComparison::Lower => {
            return Err(refuse("the copy is from an older term"));
        }
        TermComparison::First | TermComparison::Higher => 0,
        TermComparison::Same => {
            if offered.revision <= current.revision {
                return Err(refuse("the copy is not newer"));
            }
            if offered.plain_log_entries > current.plain_log_entries {
                return Err(refuse("the copy reopens the audit log"));
            }
            if offered.audit_log.starts_with(&current.audit_log) {
                current.audit_log.len()
            } else if has_only_sealed_since(current, offered) {
                0
            } else {
                return Err(refuse("the copy rewrites the audit log"));
            }
        }
    };
    verify_chain_suffix(&offered.audit_log, verified_length, signers)
        .map_err(|problem| refuse(&problem.to_string()))?;
    Ok(learned)
}

fn replaces_removed_leader(
    current_term: &ServerTerm,
    offered: &StoredState,
    trust: &TrustRecord,
) -> bool {
    let leader = &current_term.claimed_by;
    let shows_removal = offered
        .devices
        .get(leader)
        .is_some_and(|device| device.revoked);
    shows_removal && trust.is_removed(leader)
}

fn compare_terms(
    offered: &ServerTerm,
    current: Option<&ServerTerm>,
) -> TermComparison {
    let Some(current) = current else {
        return TermComparison::First;
    };
    if offered.outranks(current) {
        return TermComparison::Higher;
    }
    if current.outranks(offered) {
        return TermComparison::Lower;
    }
    TermComparison::Same
}

fn keeps_audit_signers(
    current: &StoredState,
    offered: &StoredState,
    comparison: TermComparison,
) -> Result<(), ServerError> {
    let offered_signers = &offered.server_group.audit_signers;
    for (server_id, key) in &current.server_group.audit_signers {
        let is_kept = match offered_signers.get(server_id) {
            Some(offered_key) => offered_key == key,
            None => comparison != TermComparison::Same,
        };
        if !is_kept {
            return Err(refuse("the copy drops an audit signer"));
        }
    }
    let has_own_names = offered_signers
        .iter()
        .all(|(server_id, key)| &device_id_for(key) == server_id);
    if !has_own_names {
        return Err(refuse("an audit signer goes by the name of another"));
    }
    Ok(())
}

pub fn refuse(reason: &str) -> ServerError {
    ServerError::Conflict(format!("the copy was refused: {reason}"))
}
