use std::time::Duration;

use tokio::time::timeout;

use super::device_forgetting::forget_this_device;
use crate::device_files::PendingJoin;
use crate::node::Node;
use crate::node_error::NodeError;

const WITHDRAWAL_PATIENCE: Duration = Duration::from_secs(5);

pub(super) fn find_pending_join(
    node: &Node,
) -> Result<PendingJoin, NodeError> {
    let pending_join = node.device_files().load_pending_join()?;
    pending_join.ok_or(NodeError::NoPendingJoin)
}

pub(super) fn confirm_join_words(
    node: &Node,
    shown_words: Vec<String>,
) -> Result<(), NodeError> {
    let confirmed_join = PendingJoin {
        confirmed_words: shown_words,
        ..find_pending_join(node)?
    };
    node.device_files().save_pending_join(&confirmed_join)
}

pub(super) async fn refuse_join_words(node: &Node) -> Result<(), NodeError> {
    let pending_join = find_pending_join(node)?;
    let server = node.app_server()?;

    // The refusal stands whether or not this server, which may be a false
    // one, hears of it.
    let withdrawal = server.withdraw_join(pending_join.join_id);
    let _heard = timeout(WITHDRAWAL_PATIENCE, withdrawal).await;

    // This device may already be approved under its keys, and a server lets
    // the same keys join only once.
    forget_this_device(node).await
}
