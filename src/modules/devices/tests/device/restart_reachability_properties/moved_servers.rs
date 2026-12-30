use crate::device::restart_reachability_properties::restart_support::{
    RestartedServer, read_hosted_ipv4_port, read_ipv4_peer_port,
    restart_with_the_port_taken, wait_for_the_new_announcement,
};
use crate::support::hosting_steps::start_hosting_device;

#[derive(Debug)]
pub struct ServerOnNewPort {
    pub moved: RestartedServer,
    pub old_port: u16,
    pub moved_port: u16,
}

pub fn host_a_moved_server() -> Result<RestartedServer, String> {
    let hosting = start_hosting_device()?;
    restart_with_the_port_taken(hosting.device)
}

pub fn host_an_announced_moved_server() -> Result<RestartedServer, String> {
    let moved = host_a_moved_server()?;
    wait_for_the_new_announcement(&moved)?;
    Ok(moved)
}

pub fn host_a_server_on_a_new_port() -> Result<ServerOnNewPort, String> {
    let moved = host_a_moved_server()?;
    let old_port = read_ipv4_peer_port(&moved.old_address)?;
    let moved_port = read_hosted_ipv4_port(&moved.device)?;
    Ok(ServerOnNewPort {
        moved,
        old_port,
        moved_port,
    })
}
