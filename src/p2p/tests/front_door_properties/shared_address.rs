use std::net::SocketAddr;

use orchestration_p2p::endpoint_keys::EndpointKeys;
use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_p2p::peer_address::PeerAddress;
use orchestration_p2p::peer_error::PeerError;

use crate::own_machine::inside_own_machine;
use crate::street::open_machine;
use crate::town::{Machine, pair};

#[derive(Debug)]
pub struct SharedAddress {
    pub places: Vec<SocketAddr>,
    pub own_place_count: usize,
}

pub async fn share_address(
    caller_secret: &EndpointSecret,
    owner_secret: &EndpointSecret,
) -> Result<SharedAddress, PeerError> {
    let mut older_only = inside_own_machine();
    older_only
        .networks
        .retain(|network| network.own_ip.is_ipv4());
    let owner = open_machine(owner_secret, &older_only)?;
    let caller = open_machine(caller_secret, &older_only)?;
    pair(&caller, &owner)?;
    owner.start_echoing();

    let owner_keys = EndpointKeys::from_secret(owner_secret);
    let address = owner_keys.address_at(owner.front_door.own_places());
    let places = address.direct_addresses.clone();
    let mut own_place_count = 0;
    for place in &places {
        if leads_to_owner(&caller, &address, *place).await? {
            own_place_count += 1;
        }
    }
    Ok(SharedAddress {
        places,
        own_place_count,
    })
}

async fn leads_to_owner(
    caller: &Machine,
    address: &PeerAddress,
    place: SocketAddr,
) -> Result<bool, PeerError> {
    let only_this_place = PeerAddress {
        direct_addresses: vec![place],
        ..address.clone()
    };
    let link = caller.dial(&only_this_place).await?;
    Ok(link.remote_public_key() == address.endpoint_public_key)
}
