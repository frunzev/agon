use crate::device_files::PendingJoin;
use crate::node::Node;
use crate::node_error::NodeError;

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
    let _account_update = node.lock_account_updates().await;
    find_pending_join(node)?;
    node.forget_app_server()?;
    node.device_files().remove_pending_join()
}
