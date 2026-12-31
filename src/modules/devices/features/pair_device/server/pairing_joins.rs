use agon_shared::answering::{
    PathValue, ServerError, UnsignedBody, parse_json_body,
};
use agon_shared::changes::{Change, ChangeTopic};
use agon_shared::encryption::device_id_for;
use agon_shared::ids::{DeviceId, generate_uuid};
use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::accounts::build_account_view;
use super::pairing_transcripts::approver_keys_of;
use crate::devices::shared::{
    JoinAccepted, JoinOutcome, JoinRecord, JoinRequest, JoinStatus,
    PairingCode, PairingRecord, PairingSession, ServerStanding, SharedServer,
    StoredState, refuse_machine_in_use, refuse_taken_device_keys,
    register_device,
};
use crate::tasks::PresenceWatch;

pub async fn join_pairing(
    State(server): State<SharedServer>,
    UnsignedBody(body): UnsignedBody,
) -> Result<(StatusCode, Json<JoinAccepted>), ServerError> {
    let request: JoinRequest = parse_json_body(&body)?;
    let joining_id = device_id_for(&request.device.signing_public_key);
    refuse_unknown_code(&server, &request.code)?;
    let presence = server.presence_snapshot()?;
    let presence_timeout = server.settings().timings.runner_presence_timeout;
    let accepted = server.apply(&joining_id, |state, now| {
        let watch = PresenceWatch {
            presence: &presence,
            now,
            presence_timeout,
        };
        record_join(state, &request, &watch)
    })?;
    Ok((StatusCode::CREATED, Json(accepted)))
}

pub async fn show_join_status(
    State(server): State<SharedServer>,
    PathValue(join_id): PathValue<Uuid>,
) -> Result<Json<JoinStatus>, ServerError> {
    let now = server.now();
    let status =
        server.read(|state| describe_join_status(state, join_id, now))?;
    Ok(Json(status))
}

fn refuse_unknown_code(
    server: &SharedServer,
    code_text: &str,
) -> Result<(), ServerError> {
    if server.standing() == ServerStanding::Backup {
        return Err(ServerError::NotActive);
    }
    let now = server.now();
    server.read(|state| {
        let code = parse_code(code_text)?;
        find_open_session(state, &code, now).map(|_open| ())
    })
}

struct OpenedJoin {
    join_id: Uuid,
    session: PairingSession,
    trusted_device_id: DeviceId,
    approver_commitment: Vec<u8>,
}

fn record_join(
    state: &mut StoredState,
    request: &JoinRequest,
    watch: &PresenceWatch<'_>,
) -> Result<Change<JoinAccepted>, ServerError> {
    let opened = open_join(state, &request.code, watch.now)?;
    let device = register_device(&request.device, watch.now)?;
    if state.devices.contains_key(&device.id) {
        return Err(ServerError::Conflict(
            "this device is already paired".to_owned(),
        ));
    }
    if let Some(signed_address) = &device.peer_address {
        refuse_taken_device_keys(
            state,
            &device.id,
            &signed_address.address,
            watch.now,
        )?;
    }
    refuse_machine_in_use(
        state,
        device.machine_fingerprint.as_deref(),
        &opened.trusted_device_id,
        watch,
    )?;
    let approver = approver_keys_of(state, &opened.trusted_device_id)?;

    let join = JoinRecord {
        session: opened.session,
        started_by: opened.trusted_device_id,
        registration: request.device.clone(),
        joiner_nonce: None,
        approver_nonce: None,
        outcome: JoinOutcome::Waiting,
    };
    state.joins.insert(opened.join_id, join);
    let accepted = JoinAccepted {
        join_id: opened.join_id,
        approver_signing_public_key: approver.signing_public_key,
        approver_sealing_public_key: approver.sealing_public_key,
        approver_commitment: opened.approver_commitment,
    };
    let event_text = format!("{} asked to join", request.device.name);
    Ok(Change::recorded(accepted, ChangeTopic::Pairing, event_text))
}

fn parse_code(code_text: &str) -> Result<PairingCode, ServerError> {
    PairingCode::parse(code_text).map_err(|_| {
        ServerError::Invalid("the pairing code is malformed".to_owned())
    })
}

struct OpenSession<'state> {
    record: &'state PairingRecord,
    approver_commitment: &'state [u8],
}

fn find_open_session<'state>(
    state: &'state StoredState,
    code: &PairingCode,
    now: DateTime<Utc>,
) -> Result<OpenSession<'state>, ServerError> {
    let record = state
        .pairing_sessions
        .get(&String::from(code.clone()))
        .ok_or(ServerError::NotFound("the pairing session"))?;
    record.session.verify_join(code, now).map_err(|_| {
        ServerError::Conflict("the pairing session has expired".to_owned())
    })?;
    let approver_commitment =
        record.approver_commitment.as_deref().ok_or_else(|| {
            ServerError::Conflict(
                "the pairing code is not ready yet".to_owned(),
            )
        })?;
    if record.join_id.is_some() {
        return Err(ServerError::Conflict(
            "another device already joined with this code".to_owned(),
        ));
    }
    Ok(OpenSession {
        record,
        approver_commitment,
    })
}

fn open_join(
    state: &mut StoredState,
    code_text: &str,
    now: DateTime<Utc>,
) -> Result<OpenedJoin, ServerError> {
    let code = parse_code(code_text)?;
    let open = find_open_session(state, &code, now)?;
    let opened = OpenedJoin {
        join_id: generate_uuid(),
        session: open.record.session.clone(),
        trusted_device_id: open.record.started_by.clone(),
        approver_commitment: open.approver_commitment.to_vec(),
    };
    if let Some(record) = state.pairing_sessions.get_mut(&String::from(code)) {
        record.join_id = Some(opened.join_id);
    }
    Ok(opened)
}

fn describe_join_status(
    state: &StoredState,
    join_id: Uuid,
    now: DateTime<Utc>,
) -> Result<JoinStatus, ServerError> {
    let join = state
        .joins
        .get(&join_id)
        .ok_or(ServerError::NotFound("the join request"))?;
    match &join.outcome {
        JoinOutcome::Approved {
            device_id,
            introduction,
            approval_signature,
        } => {
            let account = Box::new(build_account_view(state, device_id)?);
            let approver_nonce = join.approver_nonce.clone().ok_or(
                ServerError::Internal("the approved join has no nonce"),
            )?;
            Ok(JoinStatus::Approved {
                account,
                approver_nonce,
                introduction: introduction.clone(),
                approval_signature: approval_signature.clone(),
            })
        }
        JoinOutcome::Rejected => Ok(JoinStatus::Rejected),
        JoinOutcome::Waiting if join.session.is_expired(now) => {
            Ok(JoinStatus::Expired)
        }
        JoinOutcome::Waiting => Ok(JoinStatus::Waiting {
            approver_nonce: join.approver_nonce.clone(),
        }),
    }
}
