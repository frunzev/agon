use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use orchestration_p2p::endpoint_keys::EndpointKeys;
use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_p2p::front_door::FrontDoor;
use orchestration_p2p::network::Network;
use orchestration_p2p::peer_address::PeerAddress;
use orchestration_p2p::peer_endpoint::PeerEndpoint;
use orchestration_p2p::peer_error::PeerError;
use orchestration_p2p::surroundings::{NetworkReach, Surroundings};

pub const OWN_IP: IpAddr = IpAddr::V4(Ipv4Addr::LOCALHOST);
const OWN_MACHINE: [Network; 2] = [
    Network {
        own_ip: OWN_IP,
        prefix_length: 8,
    },
    Network {
        own_ip: IpAddr::V6(Ipv6Addr::LOCALHOST),
        prefix_length: 128,
    },
];

pub fn inside_own_machine() -> Surroundings {
    Surroundings {
        networks: OWN_MACHINE.to_vec(),
        reach: NetworkReach::AnyNetwork,
    }
}

pub fn open_peer(
    secret: &EndpointSecret,
) -> Result<(PeerEndpoint, PeerAddress), PeerError> {
    let front_door = FrontDoor::open(OWN_IP, &[], inside_own_machine())?;
    let endpoint = PeerEndpoint::open(&front_door, secret)?;
    let keys = EndpointKeys::from_secret(secret);
    Ok((endpoint, keys.address_at(vec![front_door.place()])))
}
