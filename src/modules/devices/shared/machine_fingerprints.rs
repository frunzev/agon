use sha2::{Digest, Sha256};

const MACHINE_FINGERPRINT_PREFIX: &str = "orchestration-machine-v1:";
const MACHINE_FINGERPRINT_LENGTH: usize = 64;

#[must_use]
pub fn fingerprint_machine(machine_id: &str) -> String {
    let digest =
        Sha256::digest(format!("{MACHINE_FINGERPRINT_PREFIX}{machine_id}"));
    hex::encode(digest)
}

#[must_use]
pub fn is_machine_fingerprint(text: &str) -> bool {
    text.len() == MACHINE_FINGERPRINT_LENGTH
        && text.bytes().all(|byte| byte.is_ascii_hexdigit())
}
