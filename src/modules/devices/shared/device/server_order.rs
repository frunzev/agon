use agon_shared::encryption::ENDPOINT_PUBLIC_KEY_LENGTH;

use super::server_address::ServerAddress;
use crate::devices::shared::{
    NO_COURIER, PeerAddress, ServerGroup, ServerMember, TrustRecord,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OwnServerRoute {
    pub endpoint_public_key: [u8; ENDPOINT_PUBLIC_KEY_LENGTH],
    pub local_address: ServerAddress,
}

#[must_use]
pub fn order_server_addresses(
    primary: &ServerAddress,
    group: Option<&ServerGroup>,
    own_server: Option<&OwnServerRoute>,
) -> Vec<ServerAddress> {
    let mut ordered = Vec::new();
    if let Some(group) = group {
        for member in group.members_active_first() {
            let address = choose_member_address(member, own_server);
            push_new_server(&mut ordered, address);
        }
    }
    if group.is_none_or(|group| group.members.is_empty()) {
        ordered.push(primary.clone());
    }
    for known in &mut ordered {
        if is_same_server(known, primary) {
            take_over_courier(known, primary);
        }
    }
    ordered
}

#[must_use]
pub fn drop_removed_servers(
    ordered: Vec<ServerAddress>,
    group: &ServerGroup,
    record: &TrustRecord,
) -> Vec<ServerAddress> {
    let (removed, staying): (Vec<_>, Vec<_>) = group
        .members
        .iter()
        .partition(|member| record.is_removed(&member.membership.device_id));
    let names_server = |members: &[&ServerMember], address: &PeerAddress| {
        members
            .iter()
            .any(|member| is_same_peer(&member.address, address))
    };
    let mut trusted = ordered;
    trusted.retain(|address| match address {
        ServerAddress::Peer(address) => {
            !names_server(&removed, address) || names_server(&staying, address)
        }
        ServerAddress::Web(_) => true,
    });
    trusted
}

fn choose_member_address(
    member: &ServerMember,
    own_server: Option<&OwnServerRoute>,
) -> ServerAddress {
    let member_key = member.address.endpoint_public_key;
    match own_server {
        Some(own) if own.endpoint_public_key == member_key => {
            own.local_address.clone()
        }
        _ => ServerAddress::Peer(member.address.clone()),
    }
}

fn push_new_server(ordered: &mut Vec<ServerAddress>, address: ServerAddress) {
    let known_server = ordered
        .iter_mut()
        .find(|known| is_same_server(known, &address));
    match known_server {
        Some(known) => take_over_courier(known, &address),
        None => ordered.push(address),
    }
}

fn take_over_courier(known: &mut ServerAddress, other: &ServerAddress) {
    if let (ServerAddress::Peer(known), ServerAddress::Peer(other)) =
        (known, other)
        && known.courier_public_key == NO_COURIER
    {
        known.courier_public_key = other.courier_public_key;
    }
}

fn is_same_peer(first: &PeerAddress, second: &PeerAddress) -> bool {
    first.endpoint_public_key == second.endpoint_public_key
        && first.door_public_key == second.door_public_key
}

fn is_same_server(first: &ServerAddress, second: &ServerAddress) -> bool {
    match (first, second) {
        (ServerAddress::Peer(first), ServerAddress::Peer(second)) => {
            is_same_peer(first, second)
        }
        (ServerAddress::Web(first), ServerAddress::Web(second)) => {
            first == second
        }
        _ => false,
    }
}
