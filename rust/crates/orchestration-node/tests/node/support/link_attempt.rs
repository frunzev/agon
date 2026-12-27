use orchestration_core::peer_address::PeerAddress;
use orchestration_p2p::endpoint_secret::EndpointSecret;

use super::link_points::open_point;
use super::runner_access::test_runtime;
use super::test_device::describe;

pub fn is_link_answered(
    caller_secret: &EndpointSecret,
    device: &PeerAddress,
) -> Result<bool, String> {
    let runtime = test_runtime()?;
    runtime.block_on(async {
        let caller = open_point(caller_secret).map_err(describe)?;
        let answer = caller.call_device(device).await;
        caller.close().await;
        Ok(answer.is_ok())
    })
}
