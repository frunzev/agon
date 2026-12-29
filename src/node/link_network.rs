use std::io;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::path::Path;
use std::time::Duration;

use orchestration_p2p::courier::public_relays;
use orchestration_p2p::front_door::FrontDoor;
use orchestration_p2p::network::Network;
use orchestration_p2p::network_watch::{
    Interface, describe_networks, get_if_addrs, watch_networks,
};
use orchestration_p2p::surroundings::{NetworkReach, Surroundings};
use tokio::time::sleep;

use crate::device_files::{read_json_file, write_json_file};
use crate::link_logging::{
    NETWORKS_NOT_WATCHED, PORT_NOT_READ, REACH_NOT_READ, REACH_NOT_SAVED,
    log_link_failure,
};
use crate::node_configuration::LinkNetworkChoice;
use crate::node_error::NodeError;

const WATCHING_RETRY_PAUSE: Duration = Duration::from_secs(2);

const EVERY_IP: IpAddr = IpAddr::V6(Ipv6Addr::UNSPECIFIED);
const OWN_IP: IpAddr = IpAddr::V4(Ipv4Addr::LOCALHOST);
const THIS_COMPUTER: Network = Network {
    own_ip: OWN_IP,
    prefix_length: 8,
};

pub fn reopen_front_door(
    choice: LinkNetworkChoice,
    port_path: &Path,
) -> Result<FrontDoor, NodeError> {
    let earlier_port = read_earlier_port(port_path);
    let front_door = open_front_door(choice, earlier_port)?;
    let port = front_door.place().port();
    if earlier_port != Some(port) {
        write_json_file(port_path, &port)?;
    }
    Ok(front_door)
}

fn read_earlier_port(port_path: &Path) -> Option<u16> {
    match read_json_file(port_path) {
        Ok(earlier_port) => earlier_port,
        Err(problem) => {
            log_link_failure(PORT_NOT_READ, &problem);
            None
        }
    }
}

pub fn open_front_door(
    choice: LinkNetworkChoice,
    earlier_port: Option<u16>,
) -> Result<FrontDoor, NodeError> {
    let networks = read_chosen_networks(choice, &get_if_addrs)
        .map_err(NodeError::NetworksUnreadable)?;
    let ip = choose_waiting_ip(choice);
    let ports = earlier_port.as_slice();
    let front_door = FrontDoor::open(ip, ports, Surroundings { networks })?;
    if choice == LinkNetworkChoice::EveryNetwork {
        front_door.send_couriers_through(public_relays());
    }
    Ok(front_door)
}

#[must_use]
pub fn choose_waiting_ip(choice: LinkNetworkChoice) -> IpAddr {
    match choice {
        LinkNetworkChoice::EveryNetwork => EVERY_IP,
        LinkNetworkChoice::ThisComputer => OWN_IP,
    }
}

#[must_use]
pub fn settle_network_reach(
    record_path: &Path,
    has_account: bool,
) -> NetworkReach {
    match read_json_file(record_path) {
        Ok(Some(chosen_reach)) => chosen_reach,
        Ok(None) => record_first_reach(record_path, has_account),
        Err(problem) => {
            log_link_failure(REACH_NOT_READ, &problem);
            NetworkReach::SameNetworkOnly
        }
    }
}

fn record_first_reach(record_path: &Path, has_account: bool) -> NetworkReach {
    let first_reach = if has_account {
        NetworkReach::AnyNetwork
    } else {
        NetworkReach::SameNetworkOnly
    };
    if let Err(problem) = write_json_file(record_path, &first_reach) {
        log_link_failure(REACH_NOT_SAVED, &problem);
    }
    first_reach
}

pub async fn keep_watching_networks(
    front_door: FrontDoor,
    choice: LinkNetworkChoice,
    read_cards: impl Fn() -> io::Result<Vec<Interface>>,
) {
    loop {
        let watching = watch_networks(&front_door, || {
            read_chosen_networks(choice, &read_cards)
        });
        let Err(problem) = watching.await;
        log_link_failure(NETWORKS_NOT_WATCHED, &problem);
        sleep(WATCHING_RETRY_PAUSE).await;
    }
}

fn read_chosen_networks(
    choice: LinkNetworkChoice,
    read_cards: &dyn Fn() -> io::Result<Vec<Interface>>,
) -> io::Result<Vec<Network>> {
    match choice {
        LinkNetworkChoice::EveryNetwork => {
            Ok(describe_networks(&read_cards()?))
        }
        LinkNetworkChoice::ThisComputer => Ok(vec![THIS_COMPUTER]),
    }
}
