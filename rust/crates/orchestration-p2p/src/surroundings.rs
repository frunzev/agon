use std::collections::BTreeSet;
use std::net::{IpAddr, SocketAddr};

use orchestration_core::device::RunnerLink;
use orchestration_security::peer_address_check::DIRECT_ADDRESS_LIMIT;
use serde::{Deserialize, Serialize};

use crate::network::{Network, is_internet_ip, write_plainly};

const ROUNDS_FOR_NEAR_PLACES: u32 = 2;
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
    pub reach: NetworkReach,
}

impl Surroundings {
    #[must_use]
    pub fn shares_network_with(&self, ip: IpAddr) -> bool {
        self.networks.iter().any(|network| network.contains(ip))
    }

    #[must_use]
    pub fn allows(&self, ip: IpAddr) -> bool {
        match self.reach {
            NetworkReach::AnyNetwork => true,
            NetworkReach::SameNetworkOnly => self.shares_network_with(ip),
        }
    }

    #[must_use]
    pub fn choose_places(
        &self,
        places: &[SocketAddr],
        round: u32,
    ) -> Vec<SocketAddr> {
        let mut near_places = Vec::new();
        let mut far_places = Vec::new();
        for place in places {
            let place = write_plainly(*place);
            if place.port() == NO_PORT {
                continue;
            }
            if self.shares_network_with(place.ip()) {
                near_places.push(place);
            } else if is_internet_ip(place.ip()) && self.allows(place.ip()) {
                far_places.push(place);
            }
        }

        let may_answer_nearby =
            round < ROUNDS_FOR_NEAR_PLACES && !near_places.is_empty();
        if !may_answer_nearby {
            near_places.extend(far_places);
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
            RunnerLink::Direct
        }
    }
}
