use std::cell::RefCell;
use std::collections::BTreeMap;

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use orchestration_api::earlier_names::{
    EarlierNames, PlainNames, SealEarlierNamesRequest, SealedNames,
};
use orchestration_api::updates::ChangeTopic;
use orchestration_core::identifiers::DeviceId;
use orchestration_security::identity::DeviceIdentity;
use orchestration_security::sealing::{
    is_sealed_address, is_sealed_name, split_hidden_part,
};

use crate::authentication::SignedRequest;
use crate::change::Change;
use crate::earlier_log::{sign_log_again, visit_log_texts};
use crate::error::ServerError;
use crate::extractors::parse_json_body;
use crate::memberships::{
    is_workspace_member, require_whole_account, require_workspace_member,
};
use crate::name_visits::{NameKind, visit_workspace_names};
use crate::server::SharedServer;
use crate::stored_state::StoredState;

const LISTED_BYTES_AT_ONCE: usize = 256 * 1024;
const BYTES_BESIDE_A_NAME: usize = 128;
const SEALED_LOG: &str = "Encrypted the names in the earlier log";
const UNSEALED_NAME: &str = "only an encrypted name can replace a name";

pub async fn list_earlier_names(
    State(server): State<SharedServer>,
    request: SignedRequest,
) -> Result<Json<EarlierNames>, ServerError> {
    request.caller.require_client()?;
    let caller_id = &request.caller.device_id;
    let mut state = server.snapshot_state()?;
    Ok(Json(find_plain_names(&mut state, caller_id)))
}

pub async fn seal_earlier_names(
    State(server): State<SharedServer>,
    request: SignedRequest,
) -> Result<StatusCode, ServerError> {
    request.caller.require_client()?;
    let sealed: SealEarlierNamesRequest = parse_json_body(&request.body)?;
    for names in sealed.of_workspaces.values().chain([&sealed.of_account]) {
        check_sealed_names(names)?;
    }
    let caller_id = &request.caller.device_id;
    server.apply(caller_id, |state, _now| {
        replace_names(state, server.identity(), caller_id, &sealed)
    })?;
    Ok(StatusCode::NO_CONTENT)
}

fn find_plain_names(
    state: &mut StoredState,
    caller_id: &DeviceId,
) -> EarlierNames {
    let mut found = EarlierNames::default();
    let mut left = LISTED_BYTES_AT_ONCE;
    for workspace_id in state.workspaces.keys().copied().collect::<Vec<_>>() {
        if !is_workspace_member(state, caller_id, workspace_id) {
            continue;
        }
        let mut names = PlainNames::default();
        visit_workspace_names(state, workspace_id, &mut |kind, name| {
            note_plain_name(&mut names, &mut left, kind, name);
        });
        if names != PlainNames::default() {
            found.of_workspaces.insert(workspace_id, names);
        }
    }

    if require_whole_account(state, caller_id).is_ok() {
        for address in list_account_addresses(state) {
            let kind = NameKind::Address;
            note_plain_name(&mut found.of_account, &mut left, kind, &address);
        }
        visit_log_texts(state, &mut |text| {
            let kind = NameKind::Name;
            note_plain_name(&mut found.of_account, &mut left, kind, text);
        });
    }
    found
}

fn note_plain_name(
    found: &mut PlainNames,
    left: &mut usize,
    kind: NameKind,
    name: &str,
) {
    let is_new = match kind {
        _ if *left == 0 => false,
        NameKind::Name => {
            !is_sealed_name(name) && found.names.insert(name.to_owned())
        }
        NameKind::Address => {
            !is_sealed_address(name) && found.addresses.insert(name.to_owned())
        }
    };
    if is_new {
        *left = left.saturating_sub(name.len() + BYTES_BESIDE_A_NAME);
    }
}

fn list_account_addresses(state: &StoredState) -> Vec<String> {
    let runners = state.runners.values();
    let cached = runners.flat_map(|runner| &runner.cached_repositories);
    let deleted = &state.deleted_repositories;
    cached.chain(deleted).cloned().collect()
}

fn check_sealed_names(sealed: &SealedNames) -> Result<(), ServerError> {
    let is_every_name_sealed = sealed
        .names
        .iter()
        .all(|(plain, name)| !is_sealed_name(plain) && is_sealed_name(name));
    let is_every_address_sealed =
        sealed.addresses.iter().all(|(plain, address)| {
            let is_same_owner =
                split_hidden_part(plain).0 == split_hidden_part(address).0;
            is_same_owner
                && !is_sealed_address(plain)
                && is_sealed_address(address)
        });
    if is_every_name_sealed && is_every_address_sealed {
        return Ok(());
    }
    Err(ServerError::Invalid(UNSEALED_NAME.to_owned()))
}

fn replace_names(
    state: &mut StoredState,
    identity: &DeviceIdentity,
    caller_id: &DeviceId,
    sealed: &SealEarlierNamesRequest,
) -> Result<Change<()>, ServerError> {
    for (workspace_id, names) in &sealed.of_workspaces {
        require_workspace_member(state, caller_id, *workspace_id)?;
        visit_workspace_names(state, *workspace_id, &mut |kind, name| {
            replace_name(names, kind, name);
        });
    }
    if sealed.of_account == SealedNames::default() {
        return Ok(Change::saved_without_record(()));
    }

    require_whole_account(state, caller_id)?;
    replace_account_addresses(state, &sealed.of_account.addresses);
    let is_every_text_sealed = RefCell::new(true);
    visit_log_texts(state, &mut |text| {
        replace_name(&sealed.of_account, NameKind::Name, text);
        *is_every_text_sealed.borrow_mut() &= is_sealed_name(text);
    });
    sign_log_again(state, identity);
    if state.plain_log_entries == 0 || !is_every_text_sealed.into_inner() {
        return Ok(Change::saved_without_record(()));
    }
    state.plain_log_entries = 0;
    let event_text = SEALED_LOG.to_owned();
    Ok(Change::recorded((), ChangeTopic::Audit, event_text))
}

fn replace_name(sealed: &SealedNames, kind: NameKind, name: &mut String) {
    let sealed_names = match kind {
        NameKind::Name => &sealed.names,
        NameKind::Address => &sealed.addresses,
    };
    if let Some(sealed_name) = sealed_names.get(name) {
        name.clone_from(sealed_name);
    }
}

fn replace_account_addresses(
    state: &mut StoredState,
    sealed: &BTreeMap<String, String>,
) {
    let name_sealed =
        |address: &String| sealed.get(address).unwrap_or(address).clone();
    let deleted = &state.deleted_repositories;
    state.deleted_repositories = deleted.iter().map(name_sealed).collect();
    for runner in state.runners.values_mut() {
        let cached = &runner.cached_repositories;
        runner.cached_repositories = cached.iter().map(name_sealed).collect();
    }
}
