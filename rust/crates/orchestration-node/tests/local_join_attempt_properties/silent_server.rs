use std::net::UdpSocket;

use orchestration_node::server_address::ServerAddress;
use orchestration_p2p::endpoint_keys::EndpointKeys;
use orchestration_security::peer_addresses::generate_peer_secret;

use crate::local_network_properties::announcing::{
    Announcer, take_silent_port,
};
use crate::support::test_device::describe;

#[derive(Debug)]
pub struct SilentServer {
    _silent_port: UdpSocket,
    _announcer: Announcer,
}

impl SilentServer {
    pub fn start() -> Result<Self, String> {
        let silent_port = take_silent_port()?;
        let port = silent_port.local_addr().map_err(describe)?.port();
        let secret = generate_peer_secret().map_err(describe)?;
        let keys = EndpointKeys::from_secret(&secret);
        let address = ServerAddress::Peer(keys.address_at(Vec::new()));
        let mut announcer = Announcer::start()?;
        announcer.announce_server_address(&address.to_string(), port)?;
        Ok(Self {
            _silent_port: silent_port,
            _announcer: announcer,
        })
    }
}
