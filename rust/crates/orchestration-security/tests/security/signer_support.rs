use orchestration_security::error::SecurityError;
use orchestration_security::identity::DeviceIdentity;

#[derive(Debug)]
pub struct SampleSigner {
    pub identity: DeviceIdentity,
    pub signer_key: Vec<u8>,
}

pub fn open_signer(secret: &[u8]) -> Result<SampleSigner, SecurityError> {
    let identity = DeviceIdentity::from_secret_bytes(secret)?;
    let signer_key = identity.public_identity().signing_public_key;
    Ok(SampleSigner {
        identity,
        signer_key,
    })
}
