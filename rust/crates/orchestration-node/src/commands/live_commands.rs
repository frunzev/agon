use orchestration_core::identifiers::RunId;
use serde::Deserialize;
use serde_json::Value;

use crate::command_reply::encode_reply;
use crate::node::{DeviceSession, Node};
use crate::node_error::NodeError;
use crate::peer_side::{PeerSide, connect_to_runner, find_active_runner};

pub(super) const LIVE_COMMAND_NAMES: [&str; 2] =
    ["watch_run", "stop_watching_run"];

#[derive(Debug, Deserialize)]
#[serde(tag = "command", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum LiveCommand {
    WatchRun { run_id: RunId },
    StopWatchingRun { run_id: RunId },
}

pub(super) async fn handle_live_command(
    node: &Node,
    command: LiveCommand,
) -> Result<Value, NodeError> {
    let peer_side = node.peer_side()?;
    match command {
        LiveCommand::WatchRun { run_id } => {
            if !peer_side.watches.is_settled(run_id) {
                let session = node.open_session()?;
                link_to_runner(peer_side, &session, run_id).await?;
            }
            encode_reply(&peer_side.watches.take_view(run_id))
        }
        LiveCommand::StopWatchingRun { run_id } => {
            peer_side.watches.stop(run_id);
            Ok(Value::Null)
        }
    }
}

async fn link_to_runner(
    peer_side: &PeerSide,
    session: &DeviceSession,
    run_id: RunId,
) -> Result<(), NodeError> {
    let watches = &peer_side.watches;
    let change_count = watches.count_changes();
    let run = session.client().read_run(run_id).await?;
    let Some(runner_id) = find_active_runner(&run) else {
        watches.record_unreachable(run_id, &NodeError::NoActiveRunner);
        watches.rest(run_id, change_count);
        return Ok(());
    };
    if *runner_id == session.identity.device_id() {
        watches.stop(run_id);
        watches.rest(run_id, change_count);
        return Ok(());
    }

    let devices = session.list_devices().await?;
    match connect_to_runner(peer_side, &devices, runner_id, run_id).await {
        Ok(link) => watches.start(run_id, link),
        Err(problem) => watches.record_unreachable(run_id, &problem),
    }
    Ok(())
}
