mod account_routes;
mod attached_file_routes;
mod catalog_routes;
mod deletion_routes;
mod dialing_logging;
mod flowing_answer;
mod group_routes;
mod outgoing_request;
mod peer_dialer;
mod peer_link_route;
mod person_step_routes;
mod protected_files_routes;
mod requirement_review_routes;
mod route_paths;
mod runner_routes;
mod signed_server_client;
mod web_route;
mod work_routes;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use orchestration_api::accounts::{
    JoinAccepted, JoinRequest, JoinStatus, PairingNonce,
};
use orchestration_api::routes::{
    HEALTH, PAIRING_JOIN, PAIRING_JOIN_STATUS, PAIRING_JOINER_NONCE,
};
use orchestration_api::updates::ApiErrorBody;
use orchestration_security::identity::DeviceIdentity;
use orchestration_security::request_signing::RequestReceiver;
use reqwest::{Method, StatusCode};
use serde::Serialize;
use serde::de::DeserializeOwned;
use uuid::Uuid;

use crate::node_error::NodeError;
use crate::server_address::ServerAddress;
use outgoing_request::OutgoingRequest;
use peer_link_route::PeerLinkRoute;
use web_route::WebRoute;

pub use peer_dialer::PeerDialer;
pub use route_paths::{
    encode_path_segment, fill_identifier_route, fill_route,
};
pub use signed_server_client::SignedServerClient;

const JOIN_PLACEHOLDER: &str = "join_id";

#[derive(Clone, Debug)]
pub struct ServerClient {
    address: ServerAddress,
    routes: Arc<Vec<ServerRoute>>,
    preferred_route: Arc<AtomicUsize>,
}

#[derive(Clone, Debug)]
enum ServerRoute {
    Web(WebRoute),
    PeerLink(Arc<PeerLinkRoute>),
}

#[derive(Debug)]
struct ServerAnswer {
    status: StatusCode,
    body: Vec<u8>,
}

impl ServerClient {
    pub fn connect(
        address: &ServerAddress,
        dialer: &Arc<PeerDialer>,
    ) -> Result<Self, NodeError> {
        Self::connect_in_order(address, std::slice::from_ref(address), dialer)
    }

    pub fn connect_in_order(
        address: &ServerAddress,
        ordered_addresses: &[ServerAddress],
        dialer: &Arc<PeerDialer>,
    ) -> Result<Self, NodeError> {
        if ordered_addresses.is_empty() {
            return Err(NodeError::NoAppServer);
        }
        let mut routes = Vec::new();
        for ordered_address in ordered_addresses {
            routes.push(open_route(ordered_address, dialer)?);
        }
        Ok(Self {
            address: address.clone(),
            routes: Arc::new(routes),
            preferred_route: Arc::default(),
        })
    }

    #[must_use]
    pub fn address(&self) -> &ServerAddress {
        &self.address
    }

    #[must_use]
    pub fn signed<'client>(
        &'client self,
        identity: &'client DeviceIdentity,
    ) -> SignedServerClient<'client> {
        SignedServerClient::new(self, identity)
    }

    pub async fn check_health(&self) -> Result<(), NodeError> {
        let request = OutgoingRequest::without_body(Method::GET, HEALTH);
        self.send_unsigned(request).await?;
        Ok(())
    }

    pub async fn join_with_code(
        &self,
        join_request: &JoinRequest,
    ) -> Result<JoinAccepted, NodeError> {
        let answer = self.post_unsigned(PAIRING_JOIN, join_request).await?;
        decode_answer(&answer)
    }

    pub async fn send_joiner_nonce(
        &self,
        join_id: Uuid,
        nonce: &PairingNonce,
    ) -> Result<(), NodeError> {
        let path = fill_identifier_route(
            PAIRING_JOINER_NONCE,
            JOIN_PLACEHOLDER,
            join_id,
        );
        self.post_unsigned(&path, nonce).await?;
        Ok(())
    }

    pub async fn read_join_status(
        &self,
        join_id: Uuid,
    ) -> Result<JoinStatus, NodeError> {
        let path = fill_identifier_route(
            PAIRING_JOIN_STATUS,
            JOIN_PLACEHOLDER,
            join_id,
        );
        let request = OutgoingRequest::without_body(Method::GET, &path);
        let answer = self.send_unsigned(request).await?;
        decode_answer(&answer)
    }

    pub async fn withdraw_join(&self, join_id: Uuid) -> Result<(), NodeError> {
        let path = fill_identifier_route(
            PAIRING_JOIN_STATUS,
            JOIN_PLACEHOLDER,
            join_id,
        );
        let request = OutgoingRequest::without_body(Method::DELETE, &path);
        self.send_unsigned(request).await?;
        Ok(())
    }

    async fn post_unsigned<Body: Serialize>(
        &self,
        path: &str,
        body: &Body,
    ) -> Result<Vec<u8>, NodeError> {
        let request =
            OutgoingRequest::with_json_body(Method::POST, path, body)?;
        self.send_unsigned(request).await
    }

    async fn send_unsigned(
        &self,
        request: OutgoingRequest,
    ) -> Result<Vec<u8>, NodeError> {
        let answer = self.deliver(&request, None).await?;
        accept_answer(answer)
    }

    async fn send_signed(
        &self,
        identity: &DeviceIdentity,
        request: OutgoingRequest,
    ) -> Result<Vec<u8>, NodeError> {
        let answer = self.deliver(&request, Some(identity)).await?;
        accept_answer(answer)
    }

    async fn deliver(
        &self,
        request: &OutgoingRequest,
        signer: Option<&DeviceIdentity>,
    ) -> Result<ServerAnswer, NodeError> {
        let route_count = self.routes.len();
        let first_index = self.preferred_route.load(Ordering::Relaxed);
        let ordered_routes = self
            .routes
            .iter()
            .enumerate()
            .cycle()
            .skip(first_index)
            .take(route_count);
        let mut outcome_to_report = Err(NodeError::NoAppServer);
        for (index, route) in ordered_routes {
            let mut addressed_request = request.clone();
            if let Some(identity) = signer {
                addressed_request = addressed_request
                    .signed_for(&route.receiver(), identity)?;
            }
            let outcome = Box::pin(route.deliver(addressed_request)).await;
            if !should_try_next_server(&outcome) {
                self.preferred_route.store(index, Ordering::Relaxed);
                return outcome;
            }
            if !is_unreachable(&outcome_to_report) {
                outcome_to_report = outcome;
            }
        }
        outcome_to_report
    }
}

impl ServerRoute {
    fn receiver(&self) -> RequestReceiver {
        match self {
            Self::Web(_) => RequestReceiver::WebServer,
            Self::PeerLink(route) => route.receiver(),
        }
    }

    async fn deliver(
        &self,
        request: OutgoingRequest,
    ) -> Result<ServerAnswer, NodeError> {
        match self {
            Self::Web(route) => route.deliver(request).await,
            Self::PeerLink(route) => route.deliver(request).await,
        }
    }
}

fn open_route(
    address: &ServerAddress,
    dialer: &Arc<PeerDialer>,
) -> Result<ServerRoute, NodeError> {
    match address {
        ServerAddress::Web(web_address) => {
            Ok(ServerRoute::Web(WebRoute::open(web_address, dialer)?))
        }
        ServerAddress::Peer(peer_address) => {
            let route =
                PeerLinkRoute::new(peer_address.clone(), Arc::clone(dialer));
            Ok(ServerRoute::PeerLink(Arc::new(route)))
        }
    }
}

fn should_try_next_server(outcome: &Result<ServerAnswer, NodeError>) -> bool {
    match outcome {
        Ok(answer) => answer.status == StatusCode::MISDIRECTED_REQUEST,
        Err(
            NodeError::ServerUnreachable(_) | NodeError::OutsideOwnNetwork,
        ) => true,
        Err(_) => false,
    }
}

fn is_unreachable(outcome: &Result<ServerAnswer, NodeError>) -> bool {
    matches!(outcome, Err(NodeError::ServerUnreachable(_)))
}

fn accept_answer(answer: ServerAnswer) -> Result<Vec<u8>, NodeError> {
    if !answer.status.is_success() {
        return Err(NodeError::ServerRejected {
            status: answer.status.as_u16(),
            message: read_error_message(&answer.body, answer.status),
        });
    }
    Ok(answer.body)
}

fn read_error_message(answer: &[u8], status: StatusCode) -> String {
    if let Ok(error_body) = serde_json::from_slice::<ApiErrorBody>(answer) {
        return error_body.message;
    }
    let answer_text = String::from_utf8_lossy(answer).trim().to_owned();
    if !answer_text.is_empty() {
        return answer_text;
    }
    status.canonical_reason().unwrap_or_default().to_owned()
}

fn decode_answer<Answer: DeserializeOwned>(
    answer: &[u8],
) -> Result<Answer, NodeError> {
    serde_json::from_slice(answer).map_err(NodeError::UnreadableAnswer)
}
