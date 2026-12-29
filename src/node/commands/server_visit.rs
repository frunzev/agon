use std::sync::Arc;

use orchestration_api::accounts::{JoinAccepted, JoinRequest};
use orchestration_core::peer_address::PeerAddress;
use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_p2p::front_door::FrontDoor;
use orchestration_security::pairing::PairingCode;

use crate::link_point::LinkPoint;
use crate::node::Node;
use crate::node_error::NodeError;
use crate::server_address::ServerAddress;
use crate::server_client::{PeerDialer, ServerClient};
use crate::visitor_key::find_visitor_secret;

pub(super) async fn ask_server_to_join(
    node: &Node,
    server_address: &ServerAddress,
    code: &PairingCode,
    join_request: &JoinRequest,
) -> Result<JoinAccepted, NodeError> {
    match server_address {
        ServerAddress::Web(_) => {
            let server = node.connect_to_server(server_address)?;
            server.join_with_code(join_request).await
        }
        ServerAddress::Peer(server) => {
            let visitor_secret = find_visitor_secret(code, server).await?;
            let front_door = node.peer_side()?.front_door();
            visit_server(front_door, server, &visitor_secret, join_request)
                .await
        }
    }
}

pub(super) async fn visit_server(
    front_door: &FrontDoor,
    server: &PeerAddress,
    visitor_secret: &EndpointSecret,
    join_request: &JoinRequest,
) -> Result<JoinAccepted, NodeError> {
    let visitor = Arc::new(LinkPoint::open(front_door, visitor_secret)?);
    let dialer = Arc::new(PeerDialer::default());
    dialer.call_from(&visitor);

    let server_address = ServerAddress::Peer(server.clone());
    let client = ServerClient::connect(&server_address, &dialer)?;
    let answer = client.join_with_code(join_request).await;
    visitor.close().await;
    if matches!(answer, Err(NodeError::ServerUnreachable(_))) {
        return Err(NodeError::NoServerAcceptedCode);
    }
    answer
}
