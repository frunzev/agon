use std::io;
use std::net::{IpAddr, Ipv6Addr, SocketAddr, UdpSocket};

use agon_modules::devices::{
    EndpointSecret, PeerAddress, PeerError, Surroundings,
};

use crate::link::front_door_properties::false_courier::FalseCourier;
use crate::link::front_door_properties::linked_pair::has_mail;
use crate::link::front_door_properties::recorded_road::RecordedRoad;
use crate::link::front_door_properties::town::Machine;
use crate::link::own_machine::OWN_IP;

const OTHER_OWN_IP: IpAddr = IpAddr::V6(Ipv6Addr::LOCALHOST);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Way {
    #[default]
    Open,
    Blocked,
}

pub struct Street {
    pub listener: Machine,
    pub road: RecordedRoad,
    pub road_back: RecordedRoad,
    pub known_listener: PeerAddress,
    outside_place: UdpSocket,
    _silent_place: UdpSocket,
}

impl Street {
    pub async fn build(
        way: Way,
        caller: &Machine,
        listener: Machine,
        relay: &FalseCourier,
    ) -> Result<Self, PeerError> {
        let silent_place = open_trap(OWN_IP)?;
        let [road_end, road_back_end] = match way {
            Way::Open => [listener.place(), caller.place()],
            Way::Blocked => [place_of(&silent_place)?; 2],
        };
        let road = build_road(road_end).await?;
        let road_back = build_road(road_back_end).await?;

        let outside_place = open_trap(OTHER_OWN_IP)?;
        let known_listener = PeerAddress {
            direct_addresses: vec![place_of(&outside_place)?, road.entrance],
            ..relay.pose_as_courier_of(&listener.address)
        };
        Ok(Self {
            listener,
            road,
            road_back,
            known_listener,
            outside_place,
            _silent_place: silent_place,
        })
    }

    pub fn start_listening(
        &self,
        caller: &Machine,
        relay: &FalseCourier,
    ) -> Result<(), PeerError> {
        let known_caller = PeerAddress {
            direct_addresses: vec![self.road_back.entrance],
            ..relay.pose_as_courier_of(&caller.address)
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
