use std::mem;

use agon_shared::encryption::{DeviceIdentity, is_sealed_name};

use super::audit_log::split_event;
use super::stored_state::StoredState;
use crate::devices::shared::{AuditEntry, append_entry};

pub fn visit_log_texts(
    state: &mut StoredState,
    visit: &mut dyn FnMut(&mut String),
) {
    let plain_entries = state.audit_log.iter_mut();
    for entry in plain_entries.take(state.plain_log_entries) {
        let (acting_device, text) = split_event(&entry.event);
        let mut text = text.to_owned();
        let acting_part = acting_device.map(|device| format!("{device} "));
        visit(&mut text);
        entry.event = acting_part.unwrap_or_default() + &text;
        if let Some(detail) = &mut entry.detail {
            visit(detail);
        }
    }
}

pub fn sign_log_again(state: &mut StoredState, identity: &DeviceIdentity) {
    for entry in mem::take(&mut state.audit_log) {
        let signed = append_entry(
            &state.audit_log,
            identity,
            entry.event,
            entry.detail,
            entry.at,
        );
        state.audit_log.push(signed);
    }
}

pub fn has_only_sealed_since(
    current: &StoredState,
    offered: &StoredState,
) -> bool {
    let known_log = &current.audit_log;
    current.plain_log_entries > 0
        && offered.audit_log.len() >= known_log.len()
        && known_log.iter().zip(&offered.audit_log).enumerate().all(
            |(position, (known, sealed))| {
                let was_plain = position < current.plain_log_entries;
                known.at == sealed.at && is_kept(known, sealed, was_plain)
            },
        )
}

fn is_kept(known: &AuditEntry, offered: &AuditEntry, was_plain: bool) -> bool {
    let is_same_text = |known: &str, offered: &str| {
        known == offered || (was_plain && is_sealed_name(offered))
    };
    let (known_device, known_text) = split_event(&known.event);
    let (offered_device, offered_text) = split_event(&offered.event);
    let is_same_detail = match (&known.detail, &offered.detail) {
        (Some(known), Some(offered)) => is_same_text(known, offered),
        (None, None) => true,
        _ => false,
    };
    known_device == offered_device
        && is_same_text(known_text, offered_text)
        && is_same_detail
}
