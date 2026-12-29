use std::collections::BTreeSet;
use std::fmt;
use std::net::{Ipv6Addr, SocketAddr};

use orchestration_p2p::doorkeeper::{Arrival, Doorkeeper, Letter, Route};
use orchestration_p2p::endpoint_keys::EndpointKeys;
use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_p2p::inner_address::{inner_address_of, is_courier_place};
use orchestration_p2p::peer_address::PeerAddress;
use orchestration_p2p::peer_error::PeerError;
use orchestration_p2p::sealed_datagram::SendTime;
use proptest::prelude::*;

use crate::any_secret::any_secret;

pub const MILLISECOND: SendTime = 1_000_000;
pub const SECOND: SendTime = 1_000 * MILLISECOND;
pub const MINUTE: SendTime = 60 * SECOND;
pub const STATION_CASES: u32 = 64;
const ENDLESS_LETTER_COUNT: usize = 10_000;
const INTERNET_START: u128 = 0x2001 << 112;
const PLACE_BITS: u128 = u128::MAX >> 16;
const EARLIEST_START: SendTime = 1_700_000_000 * SECOND;
const LATEST_START: SendTime = 4_000_000_000 * SECOND;

pub struct Station {
    pub address: PeerAddress,
    pub place: SocketAddr,
    pub doorkeeper: Doorkeeper,
}

impl Station {
    pub fn new(secret: &EndpointSecret, place: SocketAddr) -> Self {
        Self::open_at(secret, place, SendTime::MIN)
    }

    pub fn open_at(
        secret: &EndpointSecret,
        place: SocketAddr,
        opened_at: SendTime,
    ) -> Self {
        let keys = EndpointKeys::from_secret(secret);
        let address = keys.address_at(vec![place]);
        let mut doorkeeper = Doorkeeper::new(keys, opened_at);
        doorkeeper.stand_at(vec![place]);
        Self {
            address,
            place,
            doorkeeper,
        }
    }

    pub fn key(&self) -> [u8; 32] {
        self.address.endpoint_public_key
    }

    pub fn hear(
        &mut self,
        datagram: &[u8],
        from: SocketAddr,
        now: SendTime,
    ) -> Result<Arrival, PeerError> {
        let is_carried = is_courier_place(self.place);
        let route = Route {
            remote: from,
            local: (!is_carried).then_some(self.place),
        };
        self.doorkeeper.receive(datagram, route, now)
    }

    pub fn greet(
        &mut self,
        other: &Station,
        now: SendTime,
    ) -> Result<Letter, PeerError> {
        self.greet_naming(vec![self.place], other, now)
    }

    pub fn greet_naming(
        &mut self,
        own_places: Vec<SocketAddr>,
        other: &Station,
        now: SendTime,
    ) -> Result<Letter, PeerError> {
        self.doorkeeper.stand_at(own_places);
        let greeting =
            self.doorkeeper.greet(&other.key(), other.place, now)?;
        greeting.ok_or(PeerError::Unreachable)
    }

    pub fn send(
        &mut self,
        other: &Station,
        packet: &[u8],
        now: SendTime,
    ) -> Result<Vec<Letter>, PeerError> {
        let to_other = inner_address_of(&other.key());
        self.doorkeeper.send_packet(to_other, packet, now)
    }

    pub fn send_last(
        &mut self,
        other: &Station,
        packet: &[u8],
        now: SendTime,
    ) -> Result<Letter, PeerError> {
        let mut letters = self.send(other, packet, now)?;
        letters.pop().ok_or(PeerError::Unreachable)
    }

    pub fn knows_way_to(&self, other: &Station) -> Option<SocketAddr> {
        let route = self.doorkeeper.route_to(&other.key());
        route.map(|route| route.remote)
    }
}

impl fmt::Debug for Station {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Station at {}", self.place)
    }
}

pub fn pair(
    first: &mut Station,
    second: &mut Station,
) -> Result<(), PeerError> {
    first.doorkeeper.remember(&second.address)?;
    second.doorkeeper.remember(&first.address)
}

pub fn open_stations(
    secrets: &[EndpointSecret; 2],
    places: [SocketAddr; 2],
    opened_at: SendTime,
) -> Result<[Station; 2], PeerError> {
    let mut laptop = Station::open_at(&secrets[0], places[0], opened_at);
    let mut home = Station::open_at(&secrets[1], places[1], opened_at);
    pair(&mut laptop, &mut home)?;
    Ok([laptop, home])
}

pub fn exchange_letters(
    writer: &mut Station,
    reader: &mut Station,
    first_letters: Vec<Letter>,
    now: SendTime,
) -> Result<usize, PeerError> {
    let mut letter_count = first_letters.len();
    let mut to_reader = first_letters;
    while !to_reader.is_empty() {
        let to_writer = carry(to_reader, writer.place, reader, now)?;
        letter_count += to_writer.len();
        to_reader = carry(to_writer, reader.place, writer, now)?;
        letter_count += to_reader.len();
        if letter_count > ENDLESS_LETTER_COUNT {
            return Err(PeerError::Unreachable);
        }
    }
    Ok(letter_count)
}

fn carry(
    letters: Vec<Letter>,
    from: SocketAddr,
    reader: &mut Station,
    now: SendTime,
) -> Result<Vec<Letter>, PeerError> {
    let mut replies = Vec::new();
    for letter in letters {
        if letter.route.remote == reader.place {
            replies.extend(read_out(&letter, from, reader, now)?);
        }
    }
    Ok(replies)
}

pub fn read_out(
    letter: &Letter,
    from: SocketAddr,
    reader: &mut Station,
    now: SendTime,
) -> Result<Vec<Letter>, PeerError> {
    Ok(take_letters(reader.hear(&letter.datagram, from, now)?))
}

pub fn take_letters(arrival: Arrival) -> Vec<Letter> {
    match arrival {
        Arrival::Replies(letters) => letters,
        Arrival::Packet { question, .. } => question.into_iter().collect(),
        Arrival::Reached { answer, .. } => answer.into_iter().collect(),
        Arrival::Ignored => Vec::new(),
    }
}

pub fn places_of(letters: &[Letter]) -> BTreeSet<SocketAddr> {
    letters.iter().map(|letter| letter.route.remote).collect()
}

pub fn link(
    visitor: &mut Station,
    host: &mut Station,
    now: SendTime,
) -> Result<(), PeerError> {
    let greeting = visitor.greet(host, now)?;
    exchange_letters(visitor, host, vec![greeting], now)?;
    Ok(())
}

pub fn answer_unheard(
    visitor: &mut Station,
    host: &mut Station,
    now: SendTime,
) -> Result<Letter, PeerError> {
    let greeting = visitor.greet(host, now)?;
    let question = read_one(&greeting, visitor.place, host, now)?;
    let proof = read_one(&question, host.place, visitor, now)?;
    read_one(&proof, visitor.place, host, now)
}

fn read_one(
    letter: &Letter,
    from: SocketAddr,
    reader: &mut Station,
    now: SendTime,
) -> Result<Letter, PeerError> {
    let replies = read_out(letter, from, reader, now)?;
    replies.into_iter().next().ok_or(PeerError::Unreachable)
}

pub fn any_place() -> impl Strategy<Value = SocketAddr> {
    (any::<u128>(), 1_u16..).prop_map(|(bits, port)| {
        let place = Ipv6Addr::from(bits & PLACE_BITS | INTERNET_START);
        SocketAddr::from((place, port))
    })
}

pub fn any_two_secrets() -> impl Strategy<Value = [EndpointSecret; 2]> {
    [any_secret(), any_secret()].prop_filter(
        "two devices never have the same secret",
        |[first, second]| first != second,
    )
}

pub fn any_start() -> impl Strategy<Value = SendTime> {
    EARLIEST_START..LATEST_START
}

prop_compose! {
    fn any_two_stations()(
        first_secret in any_secret(),
        second_secret in any_secret(),
        first_place in any_place(),
        second_place in any_place(),
    ) -> (Station, Station) {
        (
            Station::new(&first_secret, first_place),
            Station::new(&second_secret, second_place),
        )
    }
}

pub fn two_stations() -> impl Strategy<Value = (Station, Station)> {
    any_two_stations().prop_filter(
        "two devices never have the same secret",
        |(first, second)| first.key() != second.key(),
    )
}

pub fn any_packet() -> impl Strategy<Value = Vec<u8>> {
    prop::collection::vec(any::<u8>(), 24..1420).prop_map(|mut packet| {
        packet[0] |= 0x40;
        packet
    })
}

pub fn meet_at(
    laptop: &mut Station,
    home: &mut Station,
    place: SocketAddr,
    now: SendTime,
) -> Result<(), PeerError> {
    let greeting = laptop.doorkeeper.greet(&home.key(), place, now)?;
    let mut to_home = vec![greeting.ok_or(PeerError::Unreachable)?];
    while let Some(letter) = to_home.pop() {
        for reply in read_out(&letter, laptop.place, home, now)? {
            to_home.extend(read_out(&reply, place, laptop, now)?);
        }
    }
    Ok(())
}
