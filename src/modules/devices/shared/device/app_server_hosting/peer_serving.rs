use std::sync::Arc;

use axum::Router;

use super::hosted_endpoint::HostedEndpoint;
use crate::devices::shared::{PeerConnection, serve_stream};

pub(super) async fn serve_over_peer_link(
    endpoint: Arc<HostedEndpoint>,
    router: Router,
) {
    while let Ok(connection) = endpoint.accept().await {
        tokio::spawn(serve_connection(connection, router.clone()));
    }
}

async fn serve_connection(connection: PeerConnection, router: Router) {
    while let Ok(stream) = connection.accept_stream().await {
        tokio::spawn(serve_stream(stream, router.clone()));
    }
}
