use orchestration_core::device::{Device, RunnerLink};
use orchestration_core::identifiers::DeviceId;

use super::PeerSide;
use crate::link_logging::{RUNNER_NOT_REACHED, log_link_failure};
use crate::node_error::NodeError;
use crate::peer_trust::open_checked_link;

pub(crate) async fn find_runner_link(
    peer_side: &PeerSide,
    devices: &[Device],
    own_id: &DeviceId,
    runner_id: &DeviceId,
) -> RunnerLink {
    if runner_id == own_id {
        return RunnerLink::LocalNetwork;
    }
    let listed_runner = devices.iter().find(|device| &device.id == runner_id);
    let Some(runner) = listed_runner else {
        return RunnerLink::Unreachable;
    };

    match try_link(peer_side, runner).await {
        Ok(runner_link) => runner_link,
        Err(problem) => {
            log_link_failure(RUNNER_NOT_REACHED, &problem);
            RunnerLink::Unreachable
        }
    }
}

async fn try_link(
    peer_side: &PeerSide,
    runner: &Device,
) -> Result<RunnerLink, NodeError> {
    let link_point = peer_side.link_point();
    let link = open_checked_link(&link_point, runner).await?;
    let runner_link = link.sender.link_kind();
    link.sender.close().await?;
    Ok(runner_link)
}
