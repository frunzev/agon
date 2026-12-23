use orchestration_p2p::peer_configuration::{
    PeerConfiguration, RelayChoice, SECRET_KEY_LENGTH,
};
use tokio::runtime::{Builder, Runtime};

pub type SecretKeyBytes = [u8; SECRET_KEY_LENGTH];

pub fn local_configuration(secret_key: SecretKeyBytes) -> PeerConfiguration {
    PeerConfiguration {
        secret_key,
        relay: RelayChoice::Disabled,
    }
}

pub fn build_runtime() -> Result<Runtime, std::io::Error> {
    Builder::new_multi_thread().enable_all().build()
}
