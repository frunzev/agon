use std::time::Duration;

use hyper::StatusCode;
use orchestration_api::accounts::{JoinAccepted, JoinRequest, PairingNonce};
use orchestration_core::device::DeviceRole;
use orchestration_core::naming::validate_name;
use orchestration_core::peer_address::PeerAddress;
use orchestration_p2p::front_door::FrontDoor;
use orchestration_security::pairing::{
    PairingCode, PairingPublicKeys, generate_pairing_nonce,
};
use tokio::task::JoinSet;
use tokio::time::timeout;

use super::device_registration::register_this_device;
use super::server_visit::{ask_server_to_join, visit_server};
use crate::device_files::{PendingJoin, PendingJoinView};
use crate::local_network::LocalNetworkSearch;
use crate::node::Node;
use crate::node_error::NodeError;
use crate::server_address::ServerAddress;
use crate::server_client::ServerClient;
use crate::visitor_key::find_visitor_secret;

const LOCAL_NETWORK_QUIET_LIMIT: Duration = Duration::from_secs(10);
const LOCAL_SERVER_ANSWER_LIMIT: Duration = Duration::from_secs(5);
const LOCAL_NETWORK_SEARCH_LIMIT: Duration = Duration::from_secs(30);
const MOST_SERVERS_ASKED_AT_ONCE: usize = 16;
const KNOWN_CODE_STATUS: StatusCode = StatusCode::CONFLICT;

type AcceptingServer = (ServerClient, JoinAccepted);
type LocalAcceptance = (PeerAddress, JoinAccepted);

#[derive(Debug)]
pub(super) struct CodeJoin {
    pub(super) server_address: Option<String>,
    pub(super) code: String,
    pub(super) device_name: String,
    pub(super) role: DeviceRole,
}

pub(super) async fn join_with_code(
    node: &Node,
    join: CodeJoin,
) -> Result<PendingJoinView, NodeError> {
    let pairing_code = PairingCode::parse(&join.code)?;
    validate_name(&join.device_name)?;
    if node.device_files().load_account()?.is_some() {
        return Err(NodeError::AccountExists);
    }
    node.refuse_plain_file_key()?;

    let identity = node.prepare_pairing_identity()?;
    let join_request = JoinRequest {
        code: String::from(pairing_code.clone()),
        device: register_this_device(
            node,
            &identity,
            join.device_name,
            join.role,
        ),
    };
    let (server, accepted) = match join.server_address {
        Some(server_text) => {
            let server_address = ServerAddress::parse(&server_text)?;
            join_server_at(node, &server_address, &pairing_code, &join_request)
                .await?
        }
        None => {
            join_server_on_local_network(node, &pairing_code, &join_request)
                .await?
        }
    };
    node.remember_app_server(&server)?;

    let joiner_nonce = generate_pairing_nonce()?;
    let nonce = PairingNonce {
        nonce: joiner_nonce.clone(),
    };
    server.send_joiner_nonce(accepted.join_id, &nonce).await?;
    let pending_join = PendingJoin {
        join_id: accepted.join_id,
        display_code: pairing_code.display(),
        joiner_nonce,
        approver: PairingPublicKeys {
            signing_public_key: accepted.approver_signing_public_key,
            sealing_public_key: accepted.approver_sealing_public_key,
        },
        approver_commitment: accepted.approver_commitment,
        confirmed_words: Vec::new(),
        asked_device: Some(join_request.device),
    };
    node.device_files().save_pending_join(&pending_join)?;
    Ok(pending_join.view())
}

async fn join_server_at(
    node: &Node,
    server_address: &ServerAddress,
    code: &PairingCode,
    join_request: &JoinRequest,
) -> Result<AcceptingServer, NodeError> {
    let accepted =
        ask_server_to_join(node, server_address, code, join_request).await?;
    let server = node.connect_to_server(server_address)?;
    Ok((server, accepted))
}

async fn join_server_on_local_network(
    node: &Node,
    code: &PairingCode,
    join_request: &JoinRequest,
) -> Result<AcceptingServer, NodeError> {
    let front_door = node.peer_side()?.front_door();
    let mut search = LocalNetworkSearch::start(front_door)?;
    let searching = join_first_accepting_server(
        front_door,
        &mut search,
        code,
        join_request,
    );
    let bounded_search = timeout(LOCAL_NETWORK_SEARCH_LIMIT, searching).await;
    let (server_address, accepted) =
        bounded_search.unwrap_or(Err(NodeError::NoServerAcceptedCode))?;
    let server =
        node.connect_to_server(&ServerAddress::Peer(server_address))?;
    Ok((server, accepted))
}

async fn join_first_accepting_server(
    front_door: &FrontDoor,
    search: &mut LocalNetworkSearch,
    code: &PairingCode,
    join_request: &JoinRequest,
) -> Result<LocalAcceptance, NodeError> {
    let mut visits = JoinSet::new();
    loop {
        tokio::select! {
            Some(server) = wait_for_next_server(search),
                if visits.len() < MOST_SERVERS_ASKED_AT_ONCE =>
            {
                visits.spawn(visit_local_server(
                    front_door.clone(),
                    server,
                    code.clone(),
                    join_request.clone(),
                ));
            }
            Some(visit) = visits.join_next() => match visit? {
                Err(refusal)
                    if !refusal.is_rejected_with(KNOWN_CODE_STATUS) => {}
                answer => return answer,
            },
            else => return Err(NodeError::NoServerAcceptedCode),
        }
    }
}

async fn visit_local_server(
    front_door: FrontDoor,
    server: PeerAddress,
    code: PairingCode,
    join_request: JoinRequest,
) -> Result<LocalAcceptance, NodeError> {
    let visitor_secret = find_visitor_secret(&code, &server).await?;
    let visit =
        visit_server(&front_door, &server, &visitor_secret, &join_request);
    let answer = timeout(LOCAL_SERVER_ANSWER_LIMIT, visit).await;
    let accepted = answer.unwrap_or(Err(NodeError::NoServerAcceptedCode))?;
    Ok((server, accepted))
}

async fn wait_for_next_server(
    search: &mut LocalNetworkSearch,
) -> Option<PeerAddress> {
    let announcing = search.next_server_address();
    let announced = timeout(LOCAL_NETWORK_QUIET_LIMIT, announcing).await;
    announced.unwrap_or_default()
}
