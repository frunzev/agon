use agon_modules::devices::{EndpointSecret, PeerAddress};

use crate::support::error_description::describe;
use crate::support::link_points::open_point;
use crate::support::runner_access::test_runtime;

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
