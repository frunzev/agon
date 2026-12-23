use orchestration_p2p::peer_address::{
    PeerAddress, add_same_machine_addresses,
};
use orchestration_p2p::peer_endpoint::PeerEndpoint;
use orchestration_security::peer_addresses::generate_peer_secret;
use tokio::runtime::Runtime;

use crate::support::direct_endpoint::bind_direct_endpoint;
use crate::support::runner_access::test_runtime;
use crate::support::test_device::describe;

#[derive(Debug)]
pub struct ListeningPeer {
    pub runtime: Runtime,
    pub endpoint: PeerEndpoint,
    pub address: PeerAddress,
}

pub fn start_listening_peer() -> Result<ListeningPeer, String> {
    let runtime = test_runtime()?;
    let peer_secret = generate_peer_secret().map_err(describe)?;
    let endpoint = runtime.block_on(bind_direct_endpoint(*peer_secret))?;
    let address = add_same_machine_addresses(endpoint.peer_address());
    Ok(ListeningPeer {
        runtime,
        endpoint,
        address,
    })
}
