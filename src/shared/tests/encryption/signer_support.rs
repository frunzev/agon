use agon_shared::encryption::{
    DeviceIdentity, ENDPOINT_PUBLIC_KEY_LENGTH, RequestReceiver, SecurityError,
};
use proptest::prelude::*;

pub const SAMPLE_RECEIVER: RequestReceiver =
    RequestReceiver::PeerServer([7; ENDPOINT_PUBLIC_KEY_LENGTH]);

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

pub fn receiver_strategy() -> impl Strategy<Value = RequestReceiver> {
    prop_oneof![
        Just(RequestReceiver::WebServer),
        any::<[u8; ENDPOINT_PUBLIC_KEY_LENGTH]>()
            .prop_map(RequestReceiver::PeerServer),
    ]
}
