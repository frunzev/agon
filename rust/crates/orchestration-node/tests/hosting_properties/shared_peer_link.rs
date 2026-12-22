use orchestration_node::node_error::NodeError;
use orchestration_node::server_address::ServerAddress;
use orchestration_node::server_client::ServerClient;

use crate::hosting_properties::hosting_desk::{
    read_hosted_peer_address, shared_hosting, use_server_within,
};

pub fn read_shared_peer_route() -> Result<ServerAddress, String> {
    let hosting = shared_hosting()?;
    let peer_address = read_hosted_peer_address(&hosting.device)?;
    Ok(ServerAddress::Peer(peer_address))
}

async fn check_health_repeatedly(
    server: &ServerClient,
    request_count: usize,
) -> Result<(), NodeError> {
    for _ in 0..request_count {
        server.check_health().await?;
    }
    Ok(())
}

pub fn check_health_on_shared_link(
    request_count: usize,
) -> Result<(), String> {
    let route = read_shared_peer_route()?;

    use_server_within(&route, async |server| {
        check_health_repeatedly(server, request_count).await
    })
}
