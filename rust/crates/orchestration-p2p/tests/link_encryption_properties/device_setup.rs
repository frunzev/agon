use orchestration_p2p::endpoint_keys::EndpointKeys;
use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_p2p::link_encryption::{
    configure_accepting, configure_dialing,
};
use orchestration_p2p::peer_error::PeerError;
use quinn::{ClientConfig, ServerConfig};

use crate::link_encryption_properties::link_lab::{LAB_PROTOCOL, LAB_STREAMS};

pub fn public_key_of(secret: &EndpointSecret) -> [u8; 32] {
    EndpointKeys::from_secret(secret)
        .address_at(Vec::new())
        .endpoint_public_key
}

pub fn dial_as_device(
    own_secret: &EndpointSecret,
    dialed_secret: &EndpointSecret,
) -> Result<ClientConfig, PeerError> {
    let own_keys = EndpointKeys::from_secret(own_secret);
    configure_dialing(&own_keys, public_key_of(dialed_secret), LAB_PROTOCOL)
}

pub fn accept_as_device(
    own_secret: &EndpointSecret,
    accepted_protocol: &[u8],
) -> Result<ServerConfig, PeerError> {
    let own_keys = EndpointKeys::from_secret(own_secret);
    configure_accepting(
        &own_keys,
        vec![accepted_protocol.to_vec()],
        LAB_STREAMS,
    )
}
