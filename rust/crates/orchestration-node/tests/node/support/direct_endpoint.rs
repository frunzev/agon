use orchestration_p2p::peer_configuration::{PeerConfiguration, RelayChoice};
use orchestration_p2p::peer_endpoint::PeerEndpoint;
use orchestration_p2p::service_endpoint::ServiceEndpoint;
use orchestration_security::peer_addresses::generate_peer_secret;

use super::test_device::describe;

pub async fn bind_direct_endpoint(
    secret_key: [u8; 32],
) -> Result<PeerEndpoint, String> {
    let configuration = PeerConfiguration {
        secret_key,
        relay: RelayChoice::Disabled,
    };
    PeerEndpoint::bind(configuration).await.map_err(describe)
}

pub async fn bind_direct_caller() -> Result<ServiceEndpoint, String> {
    let secret_key = generate_peer_secret().map_err(describe)?;
    let configuration = PeerConfiguration {
        secret_key: *secret_key,
        relay: RelayChoice::Disabled,
    };
    ServiceEndpoint::bind(configuration, Vec::new())
        .await
        .map_err(describe)
}
