use std::sync::Arc;

use axum::Router;
use orchestration_p2p::peer_connection::PeerConnection;
use orchestration_server::serve_stream;

use super::hosted_endpoint::HostedEndpoint;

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
