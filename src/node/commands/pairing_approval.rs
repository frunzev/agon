use chrono::{DateTime, Utc};
use orchestration_api::accounts::{
    ApprovePairingRequest, JoiningDevice, PairingCommitment, PairingNonce,
    PairingRequestView,
};
use orchestration_core::device::{DeviceKind, DeviceRole, HardwareKeyKind};
use orchestration_core::device_grant::GrantedDevice;
use orchestration_core::identifiers::WorkspaceId;
use orchestration_security::device_grants::sign_device_grant;
use orchestration_security::identity::device_id_for;
use orchestration_security::pairing::{
    PairingCode, PairingPublicKeys, PairingTranscript,
    commit_to_approver_nonce, generate_pairing_nonce,
};
use serde::Serialize;

use super::shown_words::list_fingerprint_words;
use crate::approver_pairings::ShownJoin;
use crate::content_sealing::{KeyRecipient, hand_over_key};
use crate::device_trust::write_introduction;
use crate::node::{DeviceSession, Node};
use crate::node_error::NodeError;

#[derive(Debug, Serialize)]
pub(super) struct PairingRequestScreen {
    code: String,
    display_code: String,
    server_address: String,
    started_at: DateTime<Utc>,
    expires_at: DateTime<Utc>,
    joining: Option<JoiningDeviceScreen>,
}

#[derive(Debug, Serialize)]
struct JoiningDeviceScreen {
    name: String,
    role: DeviceRole,
    kind: DeviceKind,
    key_kind: HardwareKeyKind,
    sealing_public_key: Vec<u8>,
    fingerprint_words: Vec<String>,
    replaces: Option<String>,
}

struct OpenedPairingRequest {
    session: DeviceSession,
    pairing_code: PairingCode,
    canonical: String,
    request: PairingRequestView,
}

pub(super) async fn start_pairing(
    node: &Node,
) -> Result<PairingRequestScreen, NodeError> {
    let session = node.open_session()?;
    node.refresh_server_group(&session).await?;
    let client = session.client();
    let created = client.start_pairing_session().await?;
    let pairing_code = PairingCode::parse(&created.code)?;
    let canonical = String::from(pairing_code.clone());

    let approver_nonce = generate_pairing_nonce()?;
    let approver = PairingPublicKeys::of_identity(&session.identity);
    let commitment = PairingCommitment {
        commitment: commit_to_approver_nonce(
            &pairing_code,
            &approver,
            &approver_nonce,
        ),
    };
    client.commit_pairing(&canonical, &commitment).await?;
    node.approver_pairings().remember_nonce(
        &pairing_code,
        approver_nonce,
        created.expires_at,
    );

    Ok(PairingRequestScreen {
        display_code: pairing_code.display(),
        code: canonical,
        server_address: node.find_current_server_address()?.to_string(),
        started_at: created.started_at,
        expires_at: created.expires_at,
        joining: None,
    })
}

pub(super) async fn read_pairing_request(
    node: &Node,
    code: &str,
) -> Result<PairingRequestScreen, NodeError> {
    let OpenedPairingRequest {
        session,
        pairing_code,
        canonical,
        request,
    } = open_pairing_request(node, code).await?;

    let mut joining_screen = None;
    if let Some(joining) = &request.joining {
        let shown_join =
            agree_on_join(node, &session, &pairing_code, joining).await?;
        joining_screen = shown_join.as_ref().map(describe_joining);
    }
    Ok(PairingRequestScreen {
        code: canonical,
        display_code: pairing_code.display(),
        server_address: node.find_current_server_address()?.to_string(),
        started_at: request.started_at,
        expires_at: request.expires_at,
        joining: joining_screen,
    })
}

pub(super) async fn approve_pairing(
    node: &Node,
    code: &str,
    workspace_ids: &[WorkspaceId],
) -> Result<(), NodeError> {
    let OpenedPairingRequest {
        session,
        pairing_code,
        canonical,
        request,
    } = open_pairing_request(node, code).await?;
    let joining = request.joining.ok_or(NodeError::NoJoiningDevice)?;
    let shown_join = agree_on_join(node, &session, &pairing_code, &joining)
        .await?
        .ok_or(NodeError::PairingWordsNotReady)?;

    let approval = sign_approval(&session, &shown_join, workspace_ids)?;
    session
        .client()
        .approve_pairing(&canonical, &approval)
        .await?;
    node.approver_pairings().forget(&pairing_code);
    Ok(())
}

fn sign_approval(
    session: &DeviceSession,
    shown_join: &ShownJoin,
    workspace_ids: &[WorkspaceId],
) -> Result<ApprovePairingRequest, NodeError> {
    let ShownJoin {
        transcript,
        joining,
    } = shown_join;
    let joining_id = device_id_for(&joining.signing_public_key);
    let recipient = KeyRecipient {
        device_id: &joining_id,
        sealing_public_key: &joining.sealing_public_key,
    };
    let mut sealed_workspace_keys = Vec::new();
    for workspace_id in workspace_ids {
        sealed_workspace_keys.push(hand_over_key(
            &session.identity,
            recipient,
            *workspace_id,
            session.keyring.chain_for(*workspace_id)?,
        )?);
    }

    let introduction = write_introduction(&session.trusted_devices.read()?)?;
    Ok(ApprovePairingRequest {
        grant: sign_device_grant(
            &session.identity,
            &GrantedDevice::from(joining),
            Utc::now(),
        ),
        approval_signature: transcript
            .sign_approval(&session.identity, &introduction)?,
        introduction,
        sealed_workspace_keys,
    })
}

async fn open_pairing_request(
    node: &Node,
    code: &str,
) -> Result<OpenedPairingRequest, NodeError> {
    let session = node.open_session()?;
    let pairing_code = PairingCode::parse(code)?;
    let canonical = String::from(pairing_code.clone());
    let request = session.client().read_pairing_request(&canonical).await?;
    Ok(OpenedPairingRequest {
        session,
        pairing_code,
        canonical,
        request,
    })
}

async fn agree_on_join(
    node: &Node,
    session: &DeviceSession,
    code: &PairingCode,
    joining: &JoiningDevice,
) -> Result<Option<ShownJoin>, NodeError> {
    let Some(joiner_nonce) = &joining.joiner_nonce else {
        return Ok(None);
    };
    let pairings = node.approver_pairings();
    let approver_nonce = pairings
        .find_approver_nonce(code)
        .ok_or(NodeError::PairingNotStartedHere)?;

    let candidate = ShownJoin {
        transcript: PairingTranscript {
            code: code.clone(),
            joiner: PairingPublicKeys {
                signing_public_key: joining.signing_public_key.clone(),
                sealing_public_key: joining.sealing_public_key.clone(),
            },
            approver: PairingPublicKeys::of_identity(&session.identity),
            joiner_nonce: joiner_nonce.clone(),
            approver_nonce,
        },
        joining: forget_reveal(joining),
    };
    let shown_join = pairings
        .pin_shown_join(candidate)
        .ok_or(NodeError::PairingNotStartedHere)?;
    require_unchanged_join(&shown_join, joining)?;

    if joining.approver_nonce.is_none() {
        let reveal = PairingNonce {
            nonce: shown_join.transcript.approver_nonce.clone(),
        };
        let canonical = String::from(code.clone());
        session
            .client()
            .reveal_pairing_nonce(&canonical, &reveal)
            .await?;
    }
    Ok(Some(shown_join))
}

fn require_unchanged_join(
    shown_join: &ShownJoin,
    joining: &JoiningDevice,
) -> Result<(), NodeError> {
    let own_nonce = &shown_join.transcript.approver_nonce;
    let is_own_reveal = joining
        .approver_nonce
        .as_ref()
        .is_none_or(|revealed| revealed == own_nonce);
    if is_own_reveal && forget_reveal(joining) == shown_join.joining {
        return Ok(());
    }
    Err(NodeError::PairingTranscriptChanged)
}

fn forget_reveal(joining: &JoiningDevice) -> JoiningDevice {
    JoiningDevice {
        approver_nonce: None,
        ..joining.clone()
    }
}

fn describe_joining(shown_join: &ShownJoin) -> JoiningDeviceScreen {
    let joining = &shown_join.joining;
    JoiningDeviceScreen {
        name: joining.name.clone(),
        role: joining.role,
        kind: joining.kind,
        key_kind: joining.key_kind,
        sealing_public_key: joining.sealing_public_key.clone(),
        fingerprint_words: list_fingerprint_words(&shown_join.transcript),
        replaces: joining.replaces.clone(),
    }
}
