mod endpoint_setup;

use std::net::{Ipv4Addr, SocketAddr};

use orchestration_p2p::peer_address::PeerAddress;

pub use endpoint_setup::{SecretKeyBytes, build_runtime, local_configuration};

pub fn localhost_address_of(peer_address: PeerAddress) -> PeerAddress {
    let mut localhost_addresses = Vec::new();
    for direct_address in &peer_address.direct_addresses {
        if direct_address.is_ipv4() {
            let localhost_port = direct_address.port();
            let localhost_address =
                SocketAddr::from((Ipv4Addr::LOCALHOST, localhost_port));
            localhost_addresses.push(localhost_address);
        }
    }
    PeerAddress {
        direct_addresses: localhost_addresses,
        ..peer_address
    }
}
