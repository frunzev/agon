use orchestration_core::peer_address::PeerAddress;
use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_p2p::visitor_secret::derive_visitor_secret;
use orchestration_security::pairing::PairingCode;
use tokio::task::{JoinError, spawn_blocking};

pub(crate) async fn find_visitor_secret(
    code: &PairingCode,
    server_address: &PeerAddress,
) -> Result<EndpointSecret, JoinError> {
    let code = code.clone();
    let server_address = server_address.clone();
    spawn_blocking(move || derive_visitor_secret(&code, &server_address)).await
}
