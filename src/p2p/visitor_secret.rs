use std::num::NonZeroU32;

use aws_lc_rs::pbkdf2::{PBKDF2_HMAC_SHA512, derive};
use orchestration_core::peer_address::PeerAddress;
use orchestration_security::pairing::PairingCode;

use crate::endpoint_secret::EndpointSecret;

const VISITOR_DOMAIN: &[u8] = b"agents-orchestration/visitor-secret/1";
const STRETCHING_ROUNDS: NonZeroU32 = NonZeroU32::MIN.saturating_add(219_999);

#[must_use]
pub fn derive_visitor_secret(
    code: &PairingCode,
    server: &PeerAddress,
) -> EndpointSecret {
    let salt = [
        VISITOR_DOMAIN,
        &server.endpoint_public_key,
        &server.door_public_key,
    ]
    .concat();
    let symbols = String::from(code.clone());
    let mut visitor_secret = EndpointSecret::default();
    derive(
        PBKDF2_HMAC_SHA512,
        STRETCHING_ROUNDS,
        &salt,
        symbols.as_bytes(),
        visitor_secret.as_mut_slice(),
    );
    visitor_secret
}
