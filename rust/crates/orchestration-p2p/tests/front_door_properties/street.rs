use std::io;
use std::net::{IpAddr, Ipv6Addr, SocketAddr, UdpSocket};

use orchestration_p2p::endpoint_keys::EndpointKeys;
use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_p2p::peer_address::PeerAddress;
use orchestration_p2p::peer_error::PeerError;
use orchestration_p2p::surroundings::Surroundings;

use crate::distant_pair::has_mail;
use crate::own_machine::OWN_IP;
use crate::recorded_road::RecordedRoad;
use crate::town::Machine;

const OTHER_OWN_IP: IpAddr = IpAddr::V6(Ipv6Addr::LOCALHOST);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Way {
    #[default]
    Open,
    Blocked,
    Forbidden,
}

pub struct Street {
    pub listener: Machine,
    pub road: RecordedRoad,
    pub road_back: RecordedRoad,
    pub known_to_caller: [PeerAddress; 2],
    outside_place: UdpSocket,
    other_computer: UdpSocket,
    _silent_place: UdpSocket,
}

impl Street {
    pub async fn build(
        way: Way,
        caller: &Machine,
        listener: Machine,
        other_secret: &EndpointSecret,
    ) -> Result<Self, PeerError> {
        let silent_place = open_trap(OWN_IP)?;
        let [road_end, road_back_end] = match way {
            Way::Open | Way::Forbidden => [listener.place(), caller.place()],
            Way::Blocked => [place_of(&silent_place)?; 2],
        };
        let road = build_road(road_end).await?;
        let road_back = build_road(road_back_end).await?;

        let outside_place = open_trap(OTHER_OWN_IP)?;
        let other_computer = open_trap(OWN_IP)?;
        let known_listener = PeerAddress {
            direct_addresses: vec![place_of(&outside_place)?, road.entrance],
            ..listener.address.clone()
        };
        let other_address = EndpointKeys::from_secret(other_secret)
            .address_at(vec![place_of(&other_computer)?]);
        Ok(Self {
            listener,
            road,
            road_back,
            known_to_caller: [known_listener, other_address],
            outside_place,
            other_computer,
            _silent_place: silent_place,
        })
    }

    pub fn start_listening(&self, caller: &Machine) -> Result<(), PeerError> {
        let known_caller = PeerAddress {
            direct_addresses: vec![self.road_back.entrance],
            ..caller.address.clone()
        };
        self.listener.endpoint.know_only(&[known_caller])?;
        self.listener.start_echoing();
        let front_door = self.listener.front_door.clone();
        tokio::spawn(async move { front_door.find_known_devices().await });
        Ok(())
    }

    pub fn is_outside_place_called(&self) -> Result<bool, PeerError> {
        has_mail(&self.outside_place).map_err(PeerError::Socket)
    }

    pub fn is_another_computer_called(&self) -> Result<bool, PeerError> {
        has_mail(&self.other_computer).map_err(PeerError::Socket)
    }
}

pub fn open_machine(
    secret: &EndpointSecret,
    surroundings: &Surroundings,
) -> Result<Machine, PeerError> {
    Machine::open_among(secret, OWN_IP, surroundings.clone())
}

fn open_trap(ip: IpAddr) -> Result<UdpSocket, PeerError> {
    UdpSocket::bind((ip, 0)).map_err(PeerError::Socket)
}

fn place_of(trap: &UdpSocket) -> Result<SocketAddr, PeerError> {
    trap.local_addr().map_err(PeerError::Socket)
}

async fn build_road(end: SocketAddr) -> Result<RecordedRoad, PeerError> {
    let road: io::Result<RecordedRoad> = RecordedRoad::build(end).await;
    road.map_err(PeerError::Socket)
}
