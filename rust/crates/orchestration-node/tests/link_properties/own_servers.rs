use std::sync::Arc;

use axum::Router;
use orchestration_node::link_point::LinkPoint;
use orchestration_node::node_error::NodeError;
use orchestration_node::server_address::ServerAddress;
use orchestration_node::server_client::{PeerDialer, ServerClient};
use orchestration_p2p::endpoint_keys::EndpointKeys;
use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_p2p::service_endpoint::{
    APP_SERVER_PROTOCOL_NAME, ServiceEndpoint,
};
use orchestration_server::serve_stream;

use crate::support::link_points::{open_own_door, open_point};

pub async fn answer_calls(endpoint: ServiceEndpoint, router: Router) {
    while let Ok(connection) = endpoint.accept().await {
        while let Ok(stream) = connection.accept_stream().await {
            tokio::spawn(serve_stream(stream, router.clone()));
        }
    }
}

pub fn open_own_server(
    link_point: &LinkPoint,
    server_secret: &EndpointSecret,
) -> Result<(ServiceEndpoint, ServerAddress), NodeError> {
    let front_door = open_own_door()?;
    let endpoint = ServiceEndpoint::open(
        &front_door,
        server_secret,
        vec![APP_SERVER_PROTOCOL_NAME.to_vec()],
    )?;
    endpoint.know_only(&[link_point.address()])?;
    let server_keys = EndpointKeys::from_secret(server_secret);
    let server = server_keys.address_at(front_door.own_places());
    Ok((endpoint, ServerAddress::Peer(server)))
}

pub fn call_in_order(
    link_point: &Arc<LinkPoint>,
    addresses: &[ServerAddress],
) -> Result<ServerClient, NodeError> {
    let dialer = Arc::new(PeerDialer::default());
    dialer.call_from(link_point);
    let first_address = addresses.first().ok_or(NodeError::NoAppServer)?;
    ServerClient::connect_in_order(first_address, addresses, &dialer)
}

pub fn call_own_servers(
    client_secret: &EndpointSecret,
    servers: Vec<(EndpointSecret, Router)>,
) -> Result<ServerClient, NodeError> {
    let link_point = Arc::new(open_point(client_secret)?);
    let mut addresses = Vec::new();
    for (server_secret, router) in servers {
        let (endpoint, address) =
            open_own_server(&link_point, &server_secret)?;
        addresses.push(address);
        tokio::spawn(answer_calls(endpoint, router));
    }
    call_in_order(&link_point, &addresses)
}
