use agon_shared::answering::{ServerError, SignedRequest};
use agon_shared::encryption::DeviceIdentity;
use agon_shared::ids::DeviceId;
use axum::Json;
use axum::extract::State;
use chrono::{DateTime, Utc};

use super::app_server::SharedServer;
use super::stored_state::StoredState;
use crate::devices::shared::{
    AuditEntry, AuditEntryView, AuditView, GENESIS_HASH, SignerKeys,
    append_entry, verify_chain,
};
use crate::workspaces::require_whole_account;

const ACTING_DEVICE_SEPARATOR: char = ' ';

pub async fn show_audit_log(
    State(server): State<SharedServer>,
    request: SignedRequest,
) -> Result<Json<AuditView>, ServerError> {
    request.caller.require_client()?;
    let caller_id = &request.caller.device_id;
    let server_identity = server.public_identity();
    let audit_view = server.read(|state| {
        require_whole_account(state, caller_id)?;
        let mut signer_keys = state.server_group.audit_signers.clone();
        signer_keys.insert(
            server_identity.device_id.clone(),
            server_identity.signing_public_key.clone(),
        );
        Ok(build_audit_view(state, &signer_keys))
    });
    Ok(Json(audit_view?))
}

#[derive(Debug)]
pub struct AuditEvent<'event> {
    pub acting_device: &'event DeviceId,
    pub text: &'event str,
    pub detail: Option<String>,
}

pub fn append_audit_event(
    state: &mut StoredState,
    server_identity: &DeviceIdentity,
    audit_event: &AuditEvent<'_>,
    now: DateTime<Utc>,
) {
    let event = format!(
        "{}{ACTING_DEVICE_SEPARATOR}{}",
        audit_event.acting_device.0, audit_event.text
    );
    let detail = audit_event.detail.clone();
    let entry =
        append_entry(&state.audit_log, server_identity, event, detail, now);
    state.audit_log.push(entry);
}

pub fn split_event(event: &str) -> (Option<&str>, &str) {
    match event.split_once(ACTING_DEVICE_SEPARATOR) {
        Some((acting_device, text)) => (Some(acting_device), text),
        None => (None, event),
    }
}

fn build_audit_view(
    state: &StoredState,
    signer_keys: &SignerKeys,
) -> AuditView {
    let chain = &state.audit_log;
    let intact = verify_chain(chain, signer_keys).is_ok();
    let entries = chain.iter().map(view_entry).collect();
    let head_hash = chain
        .last()
        .map_or(GENESIS_HASH, |entry| entry.hash.as_str());
    AuditView {
        entries,
        entry_count: chain.len() as u64,
        head_hash: head_hash.to_owned(),
        intact,
        left_out: list_left_out(state),
    }
}

pub fn list_left_out(state: &StoredState) -> Vec<AuditEntryView> {
    state.left_out_entries.iter().map(view_entry).collect()
}

fn view_entry(entry: &AuditEntry) -> AuditEntryView {
    let (acting_device, event_text) = split_event(&entry.event);
    let acting_device = acting_device.unwrap_or(&entry.device_id.0);
    AuditEntryView {
        index: entry.index as u64,
        at: entry.at,
        device_id: DeviceId(acting_device.to_owned()),
        event: event_text.to_owned(),
        detail: entry.detail.clone(),
        previous_hash: entry.previous_hash.clone(),
        hash: entry.hash.clone(),
    }
}
