#[cfg(feature = "server")]
use crate::devices::shared::forget_hosted_app_server;
use crate::devices::shared::{Node, NodeError};

pub async fn forget_this_device(node: &Node) -> Result<(), NodeError> {
    let _account_update = node.lock_account_updates().await;
    node.forget_identity()?;
    #[cfg(feature = "server")]
    forget_hosted_app_server(node).await?;
    node.forget_device_records()?;
    if let Ok(peer_side) = node.peer_side() {
        peer_side.renew_link_point(node).await?;
    }
    Ok(())
}
