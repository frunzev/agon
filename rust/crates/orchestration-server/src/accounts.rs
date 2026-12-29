use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use chrono::{DateTime, Utc};
use orchestration_api::accounts::{AccountView, CreateAccountRequest};
use orchestration_api::updates::ChangeTopic;
use orchestration_core::approval::ApprovalPolicy;
use orchestration_core::device::DeviceRole;
use orchestration_core::identifiers::DeviceId;
use orchestration_core::naming::validate_name;
use orchestration_core::protected_files::ProtectedFiles;
use orchestration_core::workspace::Workspace;
use orchestration_security::identity::device_id_for;

use crate::authentication::SignedRequest;
use crate::change::Change;
use crate::device_approvals::let_in_by;
use crate::device_registration::register_device;
use crate::error::ServerError;
use crate::extractors::parse_json_body;
use crate::memberships::{join_workspace, store_workspace_key};
use crate::server::SharedServer;
use crate::stored_state::StoredState;
use crate::unsigned_body::UnsignedBody;

const NEEDS_A_CLIENT: &str = "only a client device can create the account";

pub async fn create_account(
    State(server): State<SharedServer>,
    UnsignedBody(body): UnsignedBody,
) -> Result<(StatusCode, Json<AccountView>), ServerError> {
    let request: CreateAccountRequest = parse_json_body(&body)?;
    let setup_code_claim = server.claim_setup_code(&request.setup_code)?;
    let device_id = device_id_for(&request.device.signing_public_key);
    let public_address = server.settings().public_address.clone();
    let account_view = server.apply(&device_id, |state, now| {
        open_account(state, &request, &public_address, now)
    })?;
    setup_code_claim.invalidate()?;
    Ok((StatusCode::CREATED, Json(account_view)))
}

pub async fn show_account(
    State(server): State<SharedServer>,
    request: SignedRequest,
) -> Result<Json<AccountView>, ServerError> {
    let device_id = &request.caller.device_id;
    let has_unread_key =
        server.read(|state| Ok(state.unread_new_keys.contains(device_id)))?;
    let account_view = if has_unread_key {
        server.apply(device_id, |state, _now| {
            state.unread_new_keys.remove(device_id);
            let account_view = build_account_view(state, device_id)?;
            Ok(Change::saved_without_record(account_view))
        })?
    } else {
        server.read(|state| build_account_view(state, device_id))?
    };
    Ok(Json(account_view))
}

pub fn build_account_view(
    state: &StoredState,
    device_id: &DeviceId,
) -> Result<AccountView, ServerError> {
    let device = state
        .devices
        .get(device_id)
        .ok_or(ServerError::NotFound("the device"))?
        .clone();
    let workspaces: Vec<Workspace> = device
        .workspaces
        .iter()
        .filter_map(|workspace_id| state.workspaces.get(workspace_id))
        .cloned()
        .collect();
    let sealed_workspace_keys = state
        .workspace_keys
        .get(device_id)
        .cloned()
        .unwrap_or_default();
    let workspaces_needing_new_key = state
        .workspaces_needing_new_key
        .iter()
        .filter(|workspace_id| device.workspaces.contains(workspace_id))
        .copied()
        .collect();
    Ok(AccountView {
        device,
        workspaces,
        sealed_workspace_keys,
        workspaces_needing_new_key,
    })
}

fn open_account(
    state: &mut StoredState,
    request: &CreateAccountRequest,
    public_address: &str,
    now: DateTime<Utc>,
) -> Result<Change<AccountView>, ServerError> {
    if !state.devices.is_empty() {
        return Err(ServerError::Conflict(
            "the account already exists".to_owned(),
        ));
    }
    if request.device.role == DeviceRole::Runner {
        return Err(ServerError::Invalid(NEEDS_A_CLIENT.to_owned()));
    }
    validate_name(&request.workspace_name)?;
    let registered = register_device(&request.device, now)?;
    let own_key = registered.signing_public_key.clone();
    let sealed_key = &request.sealed_workspace_key;
    let mut device = let_in_by(&own_key, registered, &request.grant)?;
    join_workspace(&mut device, sealed_key);
    let workspace = Workspace {
        id: sealed_key.workspace_id,
        name: request.workspace_name.clone(),
        app_server_address: public_address.to_owned(),
        approval_policy: ApprovalPolicy::default(),
        protected_files: ProtectedFiles::default(),
    };

    let device_id = device.id.clone();
    state.devices.insert(device_id.clone(), device);
    state.workspaces.insert(workspace.id, workspace);
    store_workspace_key(state, &device_id, sealed_key);

    let account_view = build_account_view(state, &device_id)?;
    let event_text = format!(
        "Created the account with workspace {}",
        request.workspace_name
    );
    Ok(Change::recorded(
        account_view,
        ChangeTopic::Account,
        event_text,
    ))
}
