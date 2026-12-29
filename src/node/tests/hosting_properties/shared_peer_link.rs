use orchestration_node::node_error::NodeError;
use orchestration_node::server_client::ServerClient;

use crate::hosting_properties::hosting_desk::{
    read_hosted_peer_address, shared_hosting,
};
use crate::support::server_access::{borrow_key_of, use_peer_server};

pub fn use_shared_peer_link<Found>(
    use_server: impl AsyncFnOnce(&ServerClient) -> Result<Found, NodeError>,
) -> Result<Found, String> {
    let hosting = shared_hosting()?;
    let server_address = read_hosted_peer_address(&hosting.device)?;
    let caller_secret = borrow_key_of(&hosting.device)?;

    use_peer_server(&caller_secret, &server_address, use_server)
}
