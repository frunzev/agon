use std::net::SocketAddr;

use agon_shared::encryption::ENDPOINT_PUBLIC_KEY_LENGTH;
use agon_shared::ids::DeviceId;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

pub const DOOR_PUBLIC_KEY_LENGTH: usize = 32;
pub const COURIER_PUBLIC_KEY_LENGTH: usize = 32;
pub const NO_COURIER: [u8; COURIER_PUBLIC_KEY_LENGTH] =
    [0; COURIER_PUBLIC_KEY_LENGTH];

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PeerAddress {
    pub endpoint_public_key: [u8; ENDPOINT_PUBLIC_KEY_LENGTH],
    #[serde(default)]
    pub door_public_key: [u8; DOOR_PUBLIC_KEY_LENGTH],
    #[serde(default)]
    pub courier_public_key: [u8; COURIER_PUBLIC_KEY_LENGTH],
    pub direct_addresses: Vec<SocketAddr>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SignedPeerAddress {
    pub device_id: DeviceId,
    pub address: PeerAddress,
    pub published_at: DateTime<Utc>,
    pub signature: Vec<u8>,
}
