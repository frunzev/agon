use std::fmt;
use std::net::SocketAddr;
use std::time::Duration;

use mdns_sd::{IfKind, ServiceDaemon, ServiceInfo};
use orchestration_core::peer_address::PeerAddress;
use orchestration_p2p::front_door::FrontDoor;
use orchestration_security::server_tag::generate_server_tag;
use uuid::Uuid;

use super::{
    APP_SERVER_SERVICE_TYPE, SERVER_ADDRESS_PROPERTY, SERVER_TAG_PROPERTY,
    start_service_daemon,
};
use crate::node_error::NodeError;
use crate::server_address::ServerAddress;

const HOST_NAME_SUFFIX: &str = ".local.";
const GOODBYE_LIMIT: Duration = Duration::from_secs(1);

pub struct ServerAnnouncement {
    daemon: ServiceDaemon,
    service_name: String,
    server: PeerAddress,
    has_open_code: bool,
}

impl ServerAnnouncement {
    pub fn start(
        server: &PeerAddress,
        has_open_code: bool,
        front_door: &FrontDoor,
    ) -> Result<Self, NodeError> {
        let property = if has_open_code {
            let address = ServerAddress::Peer(server.clone());
            let shown_address = address.without_places().to_string();
            (SERVER_ADDRESS_PROPERTY, shown_address)
        } else {
            (SERVER_TAG_PROPERTY, generate_server_tag(server)?)
        };
        let fresh_name = Uuid::new_v4().simple().to_string();
        let service = ServiceInfo::new(
            APP_SERVER_SERVICE_TYPE,
            &fresh_name,
            &format!("{fresh_name}{HOST_NAME_SUFFIX}"),
            (),
            front_door.place().port(),
            &[property][..],
        );
        let mut service = service?.enable_addr_auto();
        let own_ips = server.direct_addresses.iter().map(SocketAddr::ip);
        service.set_interfaces(own_ips.map(IfKind::Addr).collect());

        let announcement = Self {
            daemon: start_service_daemon(front_door)?,
            service_name: service.get_fullname().to_owned(),
            server: server.clone(),
            has_open_code,
        };
        announcement.daemon.register(service)?;
        Ok(announcement)
    }

    pub fn renew(
        &mut self,
        server: &PeerAddress,
        has_open_code: bool,
        front_door: &FrontDoor,
    ) -> Result<(), NodeError> {
        if self.server != *server || self.has_open_code != has_open_code {
            *self = Self::start(server, has_open_code, front_door)?;
        }
        Ok(())
    }
}

impl Drop for ServerAnnouncement {
    fn drop(&mut self) {
        if let Ok(unregistering) = self.daemon.unregister(&self.service_name) {
            let _goodbye_sent = unregistering.recv_timeout(GOODBYE_LIMIT);
        }
        let _stopping = self.daemon.shutdown();
    }
}

impl fmt::Debug for ServerAnnouncement {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ServerAnnouncement")
            .field("service_name", &self.service_name)
            .finish_non_exhaustive()
    }
}
