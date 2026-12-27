use std::time::Duration;

use orchestration_core::server_group::ServerStanding;
use tokio::time::sleep;

use crate::node::Node;
use crate::node_error::NodeError;

const TAKEOVER_CHECK_PAUSE: Duration = Duration::from_millis(200);

pub(crate) async fn take_over_app_server(
    node: &Node,
) -> Result<(), NodeError> {
    node.open_session()?;
    let kept_copy = node
        .lock_hosted_app_server()
        .as_ref()
        .map(|hosted| (hosted.server(), hosted.takeover_asking()));
    let (server, asking) = kept_copy.ok_or(NodeError::NotKeepingServer)?;
    asking.confirm()?;
    while asking.read().is_confirmed() {
        sleep(TAKEOVER_CHECK_PAUSE).await;
    }
    let has_taken_over = server.standing() == ServerStanding::Active;
    has_taken_over.then_some(()).ok_or(NodeError::NoCopyWaiting)
}
