use orchestration_core::peer_address::PeerAddress;
use sha2::{Digest, Sha256};

use crate::canonical_message::encode_canonical_message;
use crate::error::SecurityError;
use crate::random_source::random_bytes;

const SERVER_TAG_DOMAIN: &str = "agents-orchestration/server-tag/1";
const NONCE_LENGTH: usize = 32;

pub fn generate_server_tag(
    server: &PeerAddress,
) -> Result<String, SecurityError> {
    let nonce = random_bytes::<NONCE_LENGTH>()?;
    let digest = digest_server_keys(server, nonce.as_slice());
    Ok(hex::encode([nonce.to_vec(), digest].concat()))
}

#[must_use]
pub fn is_server_tag_of(tag: &str, server: &PeerAddress) -> bool {
    let tag_bytes = hex::decode(tag).unwrap_or_default();
    tag_bytes
        .split_at_checked(NONCE_LENGTH)
        .is_some_and(|(nonce, digest)| {
            digest == digest_server_keys(server, nonce)
        })
}

fn digest_server_keys(server: &PeerAddress, nonce: &[u8]) -> Vec<u8> {
    let message = encode_canonical_message(
        SERVER_TAG_DOMAIN,
        &[&server.endpoint_public_key, &server.door_public_key, nonce],
    );
    Sha256::digest(&message).to_vec()
}
