use agon_shared::encryption::DeviceIdentity;
use serde::Serialize;

use super::asked_device::require_asked_device;
use super::introductions::read_introduction;
use super::join_words::find_pending_join;
use super::shown_words::list_fingerprint_words;

use crate::devices::features::pair_device::verify_approver_commitment;
use crate::devices::shared::{
    AccountSummary, JoinStatus, Node, NodeError, PairingCode,
    PairingPublicKeys, PairingTranscript, PendingJoin, summarize_account,
};

#[derive(Debug, Serialize)]
#[serde(rename_all = "snake_case")]
enum JoinState {
    Waiting,
    Approved,
    Rejected,
    Expired,
}

#[derive(Debug, Serialize)]
pub(super) struct JoinStatusView {
    state: JoinState,
    fingerprint_words: Vec<String>,
    #[serde(flatten)]
    account: Option<AccountSummary>,
}

pub(super) async fn read_join_status(
    node: &Node,
) -> Result<JoinStatusView, NodeError> {
    let pending_join = find_pending_join(node)?;
    let server = node.app_server()?;
    let status = server.read_join_status(pending_join.join_id).await?;

    let finished = match status {
        JoinStatus::Waiting { approver_nonce } => {
            let mut fingerprint_words = Vec::new();
            if let Some(nonce) = approver_nonce {
                let identity = node.find_or_create_identity()?;
                let transcript =
                    agree_on_transcript(&identity, &pending_join, nonce)?;
                fingerprint_words = list_fingerprint_words(&transcript);
            }
            return Ok(waiting_join(fingerprint_words));
        }
        JoinStatus::Approved {
            account,
            approver_nonce,
            introduction,
            approval_signature,
        } => {
            let identity = node.find_or_create_identity()?;
            let transcript =
                agree_on_transcript(&identity, &pending_join, approver_nonce)?;
            let fingerprint_words = list_fingerprint_words(&transcript);
            if fingerprint_words != pending_join.confirmed_words {
                return Ok(waiting_join(fingerprint_words));
            }
            let record = read_introduction(
                &transcript,
                &introduction,
                &approval_signature,
            )?;
            require_asked_device(
                pending_join.asked_device.as_ref(),
                &account.device,
            )?;
            let account =
                node.begin_account(&identity, &record, *account).await?;
            JoinStatusView {
                state: JoinState::Approved,
                fingerprint_words,
                account: Some(summarize_account(&account)),
            }
        }
        JoinStatus::Rejected => ended_join(JoinState::Rejected),
        JoinStatus::Expired => ended_join(JoinState::Expired),
    };
    let saved_join = node.device_files().load_pending_join()?;
    if saved_join.is_some_and(|saved| saved.join_id == pending_join.join_id) {
        node.device_files().remove_pending_join()?;
    }
    Ok(finished)
}

fn waiting_join(fingerprint_words: Vec<String>) -> JoinStatusView {
    JoinStatusView {
        state: JoinState::Waiting,
        fingerprint_words,
        account: None,
    }
}

fn ended_join(state: JoinState) -> JoinStatusView {
    JoinStatusView {
        state,
        fingerprint_words: Vec::new(),
        account: None,
    }
}

fn agree_on_transcript(
    identity: &DeviceIdentity,
    pending_join: &PendingJoin,
    approver_nonce: Vec<u8>,
) -> Result<PairingTranscript, NodeError> {
    let code = PairingCode::parse(&pending_join.display_code)?;
    verify_approver_commitment(
        &code,
        &pending_join.approver,
        &approver_nonce,
        &pending_join.approver_commitment,
    )?;
    Ok(PairingTranscript {
        code,
        joiner: PairingPublicKeys::of_identity(identity),
        approver: pending_join.approver.clone(),
        joiner_nonce: pending_join.joiner_nonce.clone(),
        approver_nonce,
    })
}
