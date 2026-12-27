use std::net::IpAddr;
use std::pin::pin;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use orchestration_core::peer_address::PeerAddress;
use orchestration_p2p::peer_connection::PeerConnection;
use orchestration_p2p::peer_error::PeerError;
use orchestration_p2p::surroundings::NetworkReach;
use tokio::time::{sleep, timeout};
use url::{Host, Url};

use super::dialing_logging::log_local_search_problem;
use crate::link_point::LinkPoint;
use crate::local_network::LocalNetworkSearch;
use crate::node_error::NodeError;
use crate::server_address::{ServerAddress, is_this_computer};

const HEAD_START: Duration = Duration::from_secs(1);
const MOVED_SERVER_SEARCH_LIMIT: Duration = Duration::from_secs(4);

pub(super) fn describe_lost_peer(problem: &PeerError) -> NodeError {
    NodeError::ServerUnreachable(problem.to_string())
}

#[derive(Debug, Default)]
pub struct PeerDialer {
    link_point: Mutex<Option<Arc<LinkPoint>>>,
}

impl PeerDialer {
    pub fn call_from(&self, link_point: &Arc<LinkPoint>) {
        *self.lock_link_point() = Some(Arc::clone(link_point));
    }

    pub(crate) fn know_servers(&self, addresses: &[ServerAddress]) {
        let mut servers = Vec::new();
        for address in addresses {
            if let ServerAddress::Peer(server) = address {
                servers.push(server.clone());
            }
        }
        if let Ok(link_point) = self.link_point() {
            link_point.know_servers(servers);
        }
    }

    pub(super) fn may_reach(&self, web_address: &Url) -> bool {
        if is_this_computer(web_address) {
            return true;
        }
        let Ok(link_point) = self.link_point() else {
            return false;
        };
        let front_door = link_point.front_door();
        match web_address.host() {
            Some(Host::Ipv4(ip)) => front_door.allows(IpAddr::V4(ip)),
            Some(Host::Ipv6(ip)) => front_door.allows(IpAddr::V6(ip)),
            Some(Host::Domain(_)) | None => {
                front_door.reach() == NetworkReach::AnyNetwork
            }
        }
    }

    pub(super) async fn dial_wherever_it_is(
        &self,
        known_server: &PeerAddress,
    ) -> Result<PeerConnection, NodeError> {
        let mut dialing = pin!(self.connect(known_server));
        let mut following = pin!(self.follow_moved_server(known_server));

        tokio::select! {
            dialed = &mut dialing => match dialed {
                Ok(connection) => Ok(connection),
                Err(problem) => following.await.ok_or(problem),
            },
            followed = &mut following => match followed {
                Some(connection) => Ok(connection),
                None => dialing.await,
            },
        }
    }

    async fn follow_moved_server(
        &self,
        known_server: &PeerAddress,
    ) -> Option<PeerConnection> {
        sleep(HEAD_START).await;
        let moved_server = self.find_moved_server(known_server).await?;
        self.connect(&moved_server).await.ok()
    }

    async fn connect(
        &self,
        server: &PeerAddress,
    ) -> Result<PeerConnection, NodeError> {
        let link_point = self.link_point()?;
        let called = link_point.call_server(server).await;
        called.map_err(|problem| describe_lost_peer(&problem))
    }

    async fn find_moved_server(
        &self,
        known_server: &PeerAddress,
    ) -> Option<PeerAddress> {
        let link_point = self.link_point().ok()?;
        let mut search =
            match LocalNetworkSearch::start(link_point.front_door()) {
                Ok(search) => search,
                Err(problem) => {
                    log_local_search_problem(&problem);
                    return None;
                }
            };
        let searching = search.find_moved_peer(known_server);
        let found = timeout(MOVED_SERVER_SEARCH_LIMIT, searching).await;
        found.unwrap_or_default()
    }

    fn link_point(&self) -> Result<Arc<LinkPoint>, NodeError> {
        self.lock_link_point()
            .clone()
            .ok_or(NodeError::NoPeerEndpoint)
    }

    fn lock_link_point(&self) -> MutexGuard<'_, Option<Arc<LinkPoint>>> {
        self.link_point
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}
