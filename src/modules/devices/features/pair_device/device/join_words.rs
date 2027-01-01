use std::time::Duration;

use tokio::time::timeout;

use super::device_forgetting::forget_this_device;
use crate::devices::shared::{Node, NodeError, PendingJoin, ServerClient};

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
    withdraw_join(&server, &pending_join).await;
    forget_this_device(node).await
}

pub(super) async fn leave_earlier_join(node: &Node) -> Result<(), NodeError> {
    let Some(pending_join) = node.device_files().load_pending_join()? else {
        return Ok(());
    };
    if let Ok(server) = node.app_server() {
        withdraw_join(&server, &pending_join).await;
    }
    forget_this_device(node).await
}

async fn withdraw_join(server: &ServerClient, pending_join: &PendingJoin) {
    let withdrawal = server.withdraw_join(pending_join.join_id);
    let _heard = timeout(WITHDRAWAL_PATIENCE, withdrawal).await;
}
