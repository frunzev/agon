#[cfg(feature = "app-server")]
mod server_announcement;
mod server_search;

#[cfg(feature = "app-server")]
pub use server_announcement::ServerAnnouncement;
pub(crate) use server_search::LocalNetworkSearch;
pub use server_search::{read_announced_address, read_known_server};

use mdns_sd::{IfKind, ServiceDaemon};
use orchestration_p2p::front_door::FrontDoor;

use crate::node_error::NodeError;

const APP_SERVER_SERVICE_TYPE: &str = "_agentorch._tcp.local.";
const SERVER_ADDRESS_PROPERTY: &str = "server_address";
const SERVER_TAG_PROPERTY: &str = "server_tag";

fn start_service_daemon(
    front_door: &FrontDoor,
) -> Result<ServiceDaemon, NodeError> {
    let daemon = ServiceDaemon::new()?;
    let is_on_this_computer = front_door.place().ip().is_loopback();
    let limited = is_on_this_computer.then(|| use_only_loopback(&daemon));
    limited.transpose()?;
    Ok(daemon)
}

fn use_only_loopback(daemon: &ServiceDaemon) -> Result<(), mdns_sd::Error> {
    daemon.disable_interface(IfKind::All)?;
    daemon.enable_interface(IfKind::LoopbackV4)
}

impl From<mdns_sd::Error> for NodeError {
    fn from(problem: mdns_sd::Error) -> Self {
        Self::LocalNetwork(problem.to_string())
    }
}
