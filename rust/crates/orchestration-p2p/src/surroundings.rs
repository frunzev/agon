use std::collections::BTreeSet;
use std::net::{IpAddr, SocketAddr};

use orchestration_core::device::RunnerLink;
use orchestration_security::peer_address_check::DIRECT_ADDRESS_LIMIT;
use serde::{Deserialize, Serialize};

use crate::network::{Network, write_plainly};

const NO_PORT: u16 = 0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NetworkReach {
    SameNetworkOnly,
    AnyNetwork,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Surroundings {
    pub networks: Vec<Network>,
}

impl Surroundings {
    #[must_use]
    pub fn shares_network_with(&self, ip: IpAddr) -> bool {
        self.networks.iter().any(|network| network.contains(ip))
    }

    #[must_use]
    pub fn choose_places(&self, places: &[SocketAddr]) -> Vec<SocketAddr> {
        let mut near_places = Vec::new();
        for place in places {
            let place = write_plainly(*place);
            if place.port() != NO_PORT && self.shares_network_with(place.ip())
            {
                near_places.push(place);
            }
        }
        near_places
    }

    #[must_use]
    pub fn all_own_places(&self, port: u16) -> Vec<SocketAddr> {
        let mut own_places = BTreeSet::new();
        for network in &self.networks {
            let own_place = SocketAddr::new(network.own_ip, port);
            own_places.insert(write_plainly(own_place));
        }
        Vec::from_iter(own_places)
    }

    #[must_use]
    pub fn own_places(&self, port: u16) -> Vec<SocketAddr> {
        let mut own_places = self.all_own_places(port);
        own_places.truncate(DIRECT_ADDRESS_LIMIT);
        own_places
    }

    #[must_use]
    pub fn choose_source(&self, source: Option<IpAddr>) -> Option<IpAddr> {
        let is_still_owned = self.networks.iter().any(|network| {
            Some(network.own_ip.to_canonical())
                == source.map(|ip| ip.to_canonical())
        });
        source.filter(|_| is_still_owned)
    }

    #[must_use]
    pub fn describe_link_to(&self, ip: IpAddr) -> RunnerLink {
        if self.shares_network_with(ip) {
            RunnerLink::LocalNetwork
        } else {
            RunnerLink::Unreachable
        }
    }
}
