use orchestration_core::peer_address::PeerAddress;
use orchestration_node::link_point::LinkPoint;
use orchestration_security::peer_addresses::generate_peer_secret;
use tokio::runtime::Runtime;

use crate::support::link_points::open_point;
use crate::support::runner_access::test_runtime;
use crate::support::test_device::describe;

#[derive(Debug)]
pub struct ListeningPeer {
    pub runtime: Runtime,
    pub link_point: LinkPoint,
}

pub fn start_listening_peer(
    known_caller: PeerAddress,
) -> Result<ListeningPeer, String> {
    let runtime = test_runtime()?;
    let peer_secret = generate_peer_secret().map_err(describe)?;
    let link_point = {
        let _entered = runtime.enter();
        open_point(&peer_secret).map_err(describe)?
    };
    link_point.know_devices(vec![known_caller]);
    Ok(ListeningPeer {
        runtime,
        link_point,
    })
}
