use std::time::Duration;

use tokio::time::{Instant, sleep};

use crate::devices::features::keep_backup::PROBE_LIMIT;
use crate::devices::shared::{
    HostedAppServer, Node, NodeError, ServerStanding,
};

const TURN_CHECK_PAUSE: Duration = Duration::from_millis(100);

pub async fn wait_for_own_turn(node: &Node) -> Result<(), NodeError> {
    let hosted_server = node
        .lock_hosted_app_server()
        .as_ref()
        .map(HostedAppServer::server);
    let Some(server) = hosted_server else {
        return Ok(());
    };

    let asked_at = Instant::now();
    loop {
        let view = server.describe_group()?;
        let is_own_turn =
            view.group.active_server_id() == Some(&server.device_id());
        let is_waiting =
            is_own_turn && view.standing == ServerStanding::Backup;
        let longest_probing: Duration =
            view.group.members.iter().map(|_| PROBE_LIMIT).sum();
        if !is_waiting || asked_at.elapsed() >= longest_probing {
            return Ok(());
        }
        sleep(TURN_CHECK_PAUSE).await;
    }
}
