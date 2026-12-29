use std::future::IntoFuture;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use orchestration_api::accounts::{
    JoinAccepted, JoinRequest, JoinStatus, PairingNonce,
};
use orchestration_api::routes::{
    PAIRING_JOIN, PAIRING_JOIN_STATUS, PAIRING_JOINER_NONCE,
};
use orchestration_node::device_trust::write_introduction;
use orchestration_node::server_address::ServerAddress;
use orchestration_node::server_client::{PeerDialer, ServerClient};
use orchestration_security::identity::DeviceIdentity;
use orchestration_security::pairing::{
    PairingCode, PairingPublicKeys, PairingTranscript,
    commit_to_approver_nonce, generate_pairing_nonce,
};
use orchestration_security::peer_addresses::sign_peer_address;
use tokio::sync::oneshot;
use uuid::Uuid;

use super::error_description::describe;
use super::granted_devices::begin_record;
use super::thread_serving::{bind_on_loopback, spawn_serving_thread};

const SERVER_NAME: &str = "relay server";

type RelayAnswer<Answer> = Result<Answer, (StatusCode, String)>;
type SharedRelay = Arc<RelayState>;

#[derive(Debug)]
struct RelayState {
    real_server: ServerClient,
    relay_identity: DeviceIdentity,
    relay_keys: PairingPublicKeys,
    transcript_toward_joiner: Mutex<Option<PairingTranscript>>,
    nonce_toward_joiner: Vec<u8>,
    nonce_toward_approver: Vec<u8>,
}

impl RelayState {
    fn lock_transcript(&self) -> MutexGuard<'_, Option<PairingTranscript>> {
        self.transcript_toward_joiner
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn sign_introduction(&self, introduction: &[u8]) -> RelayAnswer<Vec<u8>> {
        let transcript = self.lock_transcript().clone();
        let transcript =
            transcript.ok_or_else(|| refuse("nobody joined yet"))?;
        transcript
            .sign_approval(&self.relay_identity, introduction)
            .map_err(refuse)
    }
}

#[derive(Debug)]
pub struct RelayServer {
    pub address: String,
    shutdown: Option<oneshot::Sender<()>>,
    thread: Option<JoinHandle<()>>,
}

impl RelayServer {
    pub fn start(real_server_address: &str) -> Result<Self, String> {
        let bound = bind_on_loopback()?;
        let real_address =
            ServerAddress::parse(real_server_address).map_err(describe)?;
        let dialer = Arc::new(PeerDialer::default());
        let relay_identity = DeviceIdentity::generate().map_err(describe)?;
        let relay = RelayState {
            real_server: ServerClient::connect(&real_address, &dialer)
                .map_err(describe)?,
            relay_keys: PairingPublicKeys::of_identity(&relay_identity),
            relay_identity,
            transcript_toward_joiner: Mutex::default(),
            nonce_toward_joiner: generate_pairing_nonce().map_err(describe)?,
            nonce_toward_approver: generate_pairing_nonce()
                .map_err(describe)?,
        };

        let router = Router::new()
            .route(PAIRING_JOIN, post(relay_join))
            .route(PAIRING_JOINER_NONCE, post(relay_joiner_nonce))
            .route(PAIRING_JOIN_STATUS, get(relay_join_status))
            .with_state(Arc::new(relay));
        let serving = spawn_serving_thread(
            bound.listener,
            |listener| axum::serve(listener, router).into_future(),
            SERVER_NAME,
        );
        Ok(Self {
            address: bound.address,
            shutdown: Some(serving.shutdown),
            thread: Some(serving.thread),
        })
    }
}

impl Drop for RelayServer {
    fn drop(&mut self) {
        if let Some(shutdown) = self.shutdown.take() {
            let _already_stopped = shutdown.send(());
        }
        if let Some(thread) = self.thread.take() {
            let _finished = thread.join();
        }
    }
}

async fn relay_join(
    State(relay): State<SharedRelay>,
    Json(joiner_request): Json<JoinRequest>,
) -> RelayAnswer<(StatusCode, Json<JoinAccepted>)> {
    let code = PairingCode::parse(&joiner_request.code).map_err(refuse)?;
    let mut substituted_device = joiner_request.device;
    *relay.lock_transcript() = Some(PairingTranscript {
        code: code.clone(),
        joiner: PairingPublicKeys {
            signing_public_key: substituted_device.signing_public_key,
            sealing_public_key: substituted_device.sealing_public_key,
        },
        approver: relay.relay_keys.clone(),
        joiner_nonce: Vec::new(),
        approver_nonce: relay.nonce_toward_joiner.clone(),
    });
    substituted_device.signing_public_key =
        relay.relay_keys.signing_public_key.clone();
    substituted_device.sealing_public_key =
        relay.relay_keys.sealing_public_key.clone();
    substituted_device.peer_address =
        substituted_device.peer_address.map(|joiner_address| {
            sign_peer_address(
                &relay.relay_identity,
                &joiner_address.address,
                joiner_address.published_at,
            )
        });
    let substituted_request = JoinRequest {
        code: joiner_request.code,
        device: substituted_device,
    };

    let real_accepted = relay
        .real_server
        .join_with_code(&substituted_request)
        .await
        .map_err(refuse)?;
    let relay_commitment = commit_to_approver_nonce(
        &code,
        &relay.relay_keys,
        &relay.nonce_toward_joiner,
    );
    let offered = JoinAccepted {
        join_id: real_accepted.join_id,
        approver_signing_public_key: relay
            .relay_keys
            .signing_public_key
            .clone(),
        approver_sealing_public_key: relay
            .relay_keys
            .sealing_public_key
            .clone(),
        approver_commitment: relay_commitment,
    };
    Ok((StatusCode::CREATED, Json(offered)))
}

async fn relay_joiner_nonce(
    State(relay): State<SharedRelay>,
    Path(join_id): Path<Uuid>,
    Json(joiner_nonce): Json<PairingNonce>,
) -> RelayAnswer<StatusCode> {
    if let Some(transcript) = relay.lock_transcript().as_mut() {
        transcript.joiner_nonce = joiner_nonce.nonce;
    }
    let relay_nonce = PairingNonce {
        nonce: relay.nonce_toward_approver.clone(),
    };
    relay
        .real_server
        .send_joiner_nonce(join_id, &relay_nonce)
        .await
        .map_err(refuse)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn relay_join_status(
    State(relay): State<SharedRelay>,
    Path(join_id): Path<Uuid>,
) -> RelayAnswer<Json<JoinStatus>> {
    let real_status = relay
        .real_server
        .read_join_status(join_id)
        .await
        .map_err(refuse)?;
    let shown_status = match real_status {
        JoinStatus::Waiting {
            approver_nonce: Some(_),
        } => JoinStatus::Waiting {
            approver_nonce: Some(relay.nonce_toward_joiner.clone()),
        },
        JoinStatus::Approved { account, .. } => {
            let relay_record =
                begin_record(&relay.relay_identity).map_err(refuse)?;
            let introduction =
                write_introduction(&relay_record).map_err(refuse)?;
            JoinStatus::Approved {
                account,
                approver_nonce: relay.nonce_toward_joiner.clone(),
                approval_signature: relay.sign_introduction(&introduction)?,
                introduction,
            }
        }
        other_status => other_status,
    };
    Ok(Json(shown_status))
}

fn refuse(problem: impl std::fmt::Display) -> (StatusCode, String) {
    (StatusCode::BAD_GATEWAY, problem.to_string())
}
