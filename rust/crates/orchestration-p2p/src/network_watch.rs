use std::convert::Infallible;
use std::io;
use std::net::IpAddr;
use std::ops::RangeInclusive;
use std::time::Duration;

use if_addrs::IfAddr;
pub use if_addrs::{Interface, get_if_addrs};
use tokio::task::JoinSet;
use tokio::time::{Instant, interval};

use crate::front_door::FrontDoor;
use crate::network::Network;

const READING_INTERVAL: Duration = Duration::from_secs(2);
const SEARCH_INTERVAL: Duration = Duration::from_secs(25);
const BELIEVABLE_OLDER_LENGTHS: RangeInclusive<u8> = 8..=32;
const BELIEVABLE_NEWER_LENGTHS: RangeInclusive<u8> = 48..=128;

pub async fn watch_networks(
    front_door: &FrontDoor,
    read_networks: impl Fn() -> io::Result<Vec<Network>>,
) -> io::Result<Infallible> {
    let mut next_search = Instant::now();
    let mut reading_times = interval(READING_INTERVAL);
    let mut searches = JoinSet::new();
    loop {
        let now = reading_times.tick().await;
        while searches.try_join_next().is_some() {}

        // An old list may name a network that this computer has left.
        let networks = read_networks().inspect_err(|_| {
            let _has_moved = front_door.set_networks(Vec::new());
        })?;
        let has_moved = front_door.set_networks(networks);
        if has_moved || now >= next_search {
            next_search = now + SEARCH_INTERVAL;
            let front_door = front_door.clone();
            searches.spawn(async move {
                front_door.find_known_devices().await;
            });
        }
    }
}

#[must_use]
pub fn describe_networks(cards: &[Interface]) -> Vec<Network> {
    let mut networks = Vec::new();
    for card in cards {
        if card.is_oper_up() && is_usable(card.ip()) {
            networks.push(Network {
                own_ip: card.ip(),
                prefix_length: choose_prefix_length(card),
            });
        }
    }
    networks
}

fn is_usable(ip: IpAddr) -> bool {
    let needs_card_name = match ip {
        IpAddr::V4(_) => false,
        IpAddr::V6(ip) => ip.is_unicast_link_local(),
    };
    !ip.is_loopback() && !needs_card_name
}

fn choose_prefix_length(card: &Interface) -> u8 {
    let (told_length, believable_lengths) = match &card.addr {
        IfAddr::V4(older) => (older.prefixlen, BELIEVABLE_OLDER_LENGTHS),
        IfAddr::V6(newer) => (newer.prefixlen, BELIEVABLE_NEWER_LENGTHS),
    };
    let is_shared =
        !card.is_p2p() && believable_lengths.contains(&told_length);
    if is_shared {
        told_length
    } else {
        *believable_lengths.end()
    }
}
