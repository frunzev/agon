use tokio::task::{JoinError, spawn_blocking};

use crate::devices::shared::{
    EndpointSecret, PairingCode, PeerAddress, derive_visitor_secret,
};

pub async fn find_visitor_secret(
    code: &PairingCode,
    server_address: &PeerAddress,
) -> Result<EndpointSecret, JoinError> {
    let code = code.clone();
    let server_address = server_address.clone();
    spawn_blocking(move || derive_visitor_secret(&code, &server_address)).await
}
