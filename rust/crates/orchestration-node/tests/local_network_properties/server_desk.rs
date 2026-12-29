use std::net::{IpAddr, SocketAddr};
use std::time::Duration;

use mdns_sd::ResolvedService;
use orchestration_core::peer_address::PeerAddress;
use orchestration_node::local_network::ServerAnnouncement;
use orchestration_p2p::endpoint_keys::EndpointKeys;
use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_p2p::front_door::FrontDoor;
use tokio::runtime::Runtime;

use crate::hosting_properties::local_announcements::is_announced_by;
use crate::support::announcement_watching::{
    AnnouncementBrowser, WatchedAnnouncement,
};
use crate::support::link_points::open_own_door;
use crate::support::runner_access::test_runtime;
use crate::support::test_device::describe;

const HEARING_LIMIT: Duration = Duration::from_secs(60);

#[derive(Debug)]
pub struct ServerDesk {
    _runtime: Runtime,
    pub front_door: FrontDoor,
    pub keys: EndpointKeys,
}

impl ServerDesk {
    pub fn open(secret: &EndpointSecret) -> Result<Self, String> {
        let runtime = test_runtime()?;
        let front_door = {
            let _entered = runtime.enter();
            open_own_door().map_err(describe)?
        };
        Ok(Self {
            _runtime: runtime,
            front_door,
            keys: EndpointKeys::from_secret(secret),
        })
    }

    pub fn address(&self) -> PeerAddress {
        self.keys.address_at(self.front_door.own_places())
    }

    pub fn address_with(&self, ips: &[IpAddr]) -> PeerAddress {
        let port = self.front_door.place().port();
        let places = ips.iter().map(|ip| SocketAddr::new(*ip, port));
        self.keys.address_at(places.collect())
    }

    pub fn announce(
        &self,
        server: &PeerAddress,
        has_open_code: bool,
    ) -> Result<ServerAnnouncement, String> {
        ServerAnnouncement::start(server, has_open_code, &self.front_door)
            .map_err(describe)
    }
}

pub fn hear_server(
    server: &PeerAddress,
) -> Result<WatchedAnnouncement, String> {
    hear_server_when(server, |_| true)
}

pub fn hear_server_when(
    server: &PeerAddress,
    is_wanted: impl Fn(&ResolvedService) -> bool,
) -> Result<WatchedAnnouncement, String> {
    let is_of_server = is_announced_by(server);
    AnnouncementBrowser::start()?.wait_for_announcement(
        |service| is_of_server(service) && is_wanted(service),
        HEARING_LIMIT,
    )
}
