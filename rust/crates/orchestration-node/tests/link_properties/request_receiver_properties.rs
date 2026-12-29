use std::slice::from_ref;
use std::sync::{Arc, Mutex, PoisonError};

use axum::Router;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode, Uri};
use chrono::Utc;
use orchestration_api::routes::{
    BODY_HASH_HEADER, DEVICE_HEADER, NONCE_HEADER, SIGNATURE_HEADER,
    TIMESTAMP_HEADER,
};
use orchestration_core::identifiers::{AttachedFileId, WorkspaceId};
use orchestration_node::node_error::NodeError;
use orchestration_p2p::endpoint_keys::EndpointKeys;
use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_security::identity::DeviceIdentity;
use orchestration_security::request_signing::{
    RequestHeaderValues, RequestReceiver, RequestSignature, verify_request,
};
use proptest::prelude::*;
use uuid::Uuid;

use crate::link_properties::link_runtime::build_runtime;
use crate::link_properties::own_servers::call_own_servers;
use crate::support::peer_samples::any_secret;
use crate::support::property_failure::fail;

const RECEIVER_CASES: u32 = 4;
const SAVING_METHOD: &str = "PUT";

type SeenRequests = Arc<Mutex<Vec<SeenRequest>>>;

#[derive(Clone, Debug)]
struct SeenRequest {
    server_index: usize,
    path: String,
    headers: HeaderMap,
}

#[derive(Clone, Debug)]
struct NotingServer {
    index: usize,
    answer: StatusCode,
    seen_requests: SeenRequests,
}

async fn note_request(
    State(server): State<NotingServer>,
    uri: Uri,
    headers: HeaderMap,
) -> StatusCode {
    let mut seen_requests = server
        .seen_requests
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    seen_requests.push(SeenRequest {
        server_index: server.index,
        path: uri.to_string(),
        headers,
    });
    server.answer
}

fn read_signature(
    headers: &HeaderMap,
) -> Result<RequestSignature, TestCaseError> {
    let read_text = |name: &str| {
        let header = headers.get(name).ok_or_else(|| fail(name))?;
        header.to_str().map(str::to_owned).map_err(fail)
    };
    let header_values = RequestHeaderValues {
        device_id: read_text(DEVICE_HEADER)?,
        timestamp: read_text(TIMESTAMP_HEADER)?,
        nonce: read_text(NONCE_HEADER)?,
        body_hash: read_text(BODY_HASH_HEADER)?,
        signature: read_text(SIGNATURE_HEADER)?,
    };
    RequestSignature::from_header_values(&header_values).map_err(fail)
}

async fn save_at_the_last_server(
    client_secret: &EndpointSecret,
    server_secrets: &[EndpointSecret],
    identity: &Arc<DeviceIdentity>,
    contents: Vec<u8>,
) -> Result<Vec<SeenRequest>, NodeError> {
    let seen_requests = SeenRequests::default();
    let mut servers = Vec::new();
    for (index, server_secret) in server_secrets.iter().enumerate() {
        let is_last = index + 1 == server_secrets.len();
        let answer = if is_last {
            StatusCode::OK
        } else {
            StatusCode::MISDIRECTED_REQUEST
        };
        let server = NotingServer {
            index,
            answer,
            seen_requests: Arc::clone(&seen_requests),
        };
        let router = Router::new().fallback(note_request).with_state(server);
        servers.push((server_secret.clone(), router));
    }

    let client = call_own_servers(client_secret, servers)?;
    let workspace_id = WorkspaceId(Uuid::new_v4());
    let file_id = AttachedFileId(Uuid::new_v4());
    client
        .signed(identity)
        .save_attached_file(workspace_id, file_id, contents)
        .await?;

    let seen = seen_requests.lock().unwrap_or_else(PoisonError::into_inner);
    Ok(seen.clone())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(RECEIVER_CASES))]

    #[test]
    fn test_deliver_property_each_server_gets_a_request_for_it_alone(
        client_secret in any_secret(),
        server_secrets in prop::collection::vec(any_secret(), 2..5),
        contents in prop::collection::vec(any::<u8>(), 0..512),
    ) {
        let mut receivers = Vec::new();
        for secret in server_secrets.iter().chain(from_ref(&client_secret)) {
            let address = EndpointKeys::from_secret(secret).address_at(vec![]);
            let receiver =
                RequestReceiver::PeerServer(address.endpoint_public_key);
            prop_assume!(!receivers.contains(&receiver));
            receivers.push(receiver);
        }
        receivers.push(RequestReceiver::WebServer);
        let identity = DeviceIdentity::generate().map(Arc::new);
        let identity = identity.map_err(fail)?;
        let signer_key = identity.public_identity().signing_public_key;

        let seen_requests = build_runtime()?
            .block_on(save_at_the_last_server(
                &client_secret,
                &server_secrets,
                &identity,
                contents,
            ))
            .map_err(fail)?;

        prop_assert_eq!(seen_requests.len(), server_secrets.len());
        for seen in seen_requests {
            let signature = read_signature(&seen.headers)?;
            for (index, receiver) in receivers.iter().enumerate() {
                let verification = verify_request(
                    &signature,
                    &signer_key,
                    receiver,
                    SAVING_METHOD,
                    &seen.path,
                    Utc::now(),
                );
                let is_meant = index == seen.server_index;
                prop_assert_eq!(verification.is_ok(), is_meant);
            }
        }
    }
}
