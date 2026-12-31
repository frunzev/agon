use std::collections::BTreeSet;

use crate::devices::shared::{
    AuditEntry, StoredState, has_only_sealed_since, is_signed_by_known,
};

pub fn collect_left_out_entries(
    current: &StoredState,
    offered: &StoredState,
) -> Vec<AuditEntry> {
    let known_signers = &current.server_group.audit_signers;
    let shown_by_the_leader = offered
        .left_out_entries
        .iter()
        .filter(|entry| is_signed_by_known(entry, known_signers));
    let candidates = current
        .left_out_entries
        .iter()
        .chain(list_missing_entries(current, offered))
        .chain(shown_by_the_leader);

    let mut known_hashes: BTreeSet<&str> = offered
        .audit_log
        .iter()
        .map(|entry| entry.hash.as_str())
        .collect();
    let mut left_out = Vec::new();
    for entry in candidates {
        if known_hashes.insert(&entry.hash) {
            left_out.push(entry.clone());
        }
    }
    left_out
}

fn list_missing_entries<'state>(
    current: &'state StoredState,
    offered: &StoredState,
) -> &'state [AuditEntry] {
    let is_copy = current.server_group.term.is_some();
    if !is_copy || has_only_sealed_since(current, offered) {
        return &[];
    }
    let pairs = current.audit_log.iter().zip(&offered.audit_log);
    let shared_count = pairs.take_while(|(own, new)| own == new).count();
    let first_sealed = current.plain_log_entries;
    current
        .audit_log
        .get(shared_count.max(first_sealed)..)
        .unwrap_or_default()
}
