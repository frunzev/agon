use agon_shared::encryption::{SecurityError, random_bytes};
use sha2::{Digest, Sha256};

const RUN_TOKEN_LENGTH: usize = 32;

pub fn generate_run_token() -> Result<String, SecurityError> {
    let token_bytes = random_bytes::<RUN_TOKEN_LENGTH>()?;
    Ok(hex::encode(token_bytes.as_slice()))
}

#[must_use]
pub fn digest_run_token(run_token: &str) -> String {
    hex::encode(Sha256::digest(run_token))
}
