use std::ops::Deref;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use orchestration_core::peer_address::PeerAddress;
use orchestration_node::node_error::NodeError;
use orchestration_node::server_address::ServerAddress;
use orchestration_node::server_client::{PeerDialer, ServerClient};
use orchestration_p2p::endpoint_secret::EndpointSecret;
use tokio::time::timeout;

use super::link_points::open_point;
use super::runner_access::test_runtime;
use super::test_device::{TestDevice, describe};

const REQUEST_LIMIT: Duration = Duration::from_secs(40);
const LATE_ANSWER: &str = "the server did not answer in time";

static LINK_TURN: Mutex<()> = Mutex::new(());

/// The key of a device that one test at a time links with, because a real
/// device links from one place only.
pub struct BorrowedKey {
    secret: EndpointSecret,
    _turn: MutexGuard<'static, ()>,
}

impl Deref for BorrowedKey {
    type Target = EndpointSecret;

    fn deref(&self) -> &EndpointSecret {
        &self.secret
    }
}

pub fn borrow_key_of(device: &TestDevice) -> Result<BorrowedKey, String> {
    let turn = LINK_TURN.lock().unwrap_or_else(PoisonError::into_inner);
    Ok(BorrowedKey {
        secret: device.load_peer_secret()?,
        _turn: turn,
    })
}

pub fn use_server_at<Found>(
    address_text: &str,
    use_server: impl AsyncFnOnce(&ServerClient) -> Result<Found, NodeError>,
) -> Result<Found, String> {
    let address = ServerAddress::parse(address_text).map_err(describe)?;
    let dialer = Arc::new(PeerDialer::default());
    test_runtime()?.block_on(ask_server(&address, &dialer, use_server))
}

pub fn use_peer_server<Found>(
    caller_secret: &EndpointSecret,
    server: &PeerAddress,
    use_server: impl AsyncFnOnce(&ServerClient) -> Result<Found, NodeError>,
) -> Result<Found, String> {
    let address = ServerAddress::Peer(server.clone());
    test_runtime()?.block_on(async {
        let link_point = open_point(caller_secret).map_err(describe)?;
        let link_point = Arc::new(link_point);
        let dialer = Arc::new(PeerDialer::default());
        dialer.call_from(&link_point);
        let outcome = ask_server(&address, &dialer, use_server).await;
        link_point.close().await;
        outcome
    })
}

async fn ask_server<Found>(
    address: &ServerAddress,
    dialer: &Arc<PeerDialer>,
    use_server: impl AsyncFnOnce(&ServerClient) -> Result<Found, NodeError>,
) -> Result<Found, String> {
    let server = ServerClient::connect(address, dialer).map_err(describe)?;
    let bounded = timeout(REQUEST_LIMIT, use_server(&server)).await;
    let outcome = bounded.map_err(|_| LATE_ANSWER.to_owned())?;
    outcome.map_err(describe)
}

pub fn check_health_at(address_text: &str) -> Result<(), String> {
    use_server_at(address_text, async |server| server.check_health().await)
}

pub fn check_health_as(
    caller: &TestDevice,
    server: &PeerAddress,
) -> Result<(), String> {
    let caller_secret = borrow_key_of(caller)?;
    use_peer_server(&caller_secret, server, async |server| {
        server.check_health().await
    })
}
