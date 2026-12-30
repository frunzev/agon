use sha2::{Digest, Sha256};

use super::canonical_message::encode_canonical_message;

const SHOWN_CONTENT_DOMAIN: &str = "orchestration-shown-content-v1";

#[must_use]
pub fn fingerprint_shown_content(parts: &[&[u8]]) -> String {
    let message = encode_canonical_message(SHOWN_CONTENT_DOMAIN, parts);
    hex::encode(Sha256::digest(message))
}
