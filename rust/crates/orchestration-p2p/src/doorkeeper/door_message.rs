use std::net::{IpAddr, SocketAddr};

use crate::doorkeeper::way_arrivals::ArrivingWays;
use crate::doorkeeper::ways::WAY_LIMIT;
use crate::sealed_datagram::SEAL_LENGTH;

const PACKET_KIND: u8 = 0x40;
const GREETING_KIND: u8 = 1;
const ANSWER_KIND: u8 = 2;
const SMALLEST_QUIC_PACKET: usize = 1200;
const PLACE_LENGTH: usize = 18;
const NO_PORT: u16 = 0;

pub(super) const NOTE_LENGTH: usize = 2;
pub(super) const CHALLENGE_LENGTH: usize = 16;
pub(super) const LETTER_LENGTH: usize =
    SEAL_LENGTH + NOTE_LENGTH + SMALLEST_QUIC_PACKET;

pub(super) type Challenge = [u8; CHALLENGE_LENGTH];

#[derive(Clone, Debug)]
pub(super) struct Introduction {
    pub(super) challenge: Challenge,
    pub(super) own_places: Vec<SocketAddr>,
}

#[derive(Clone, Debug)]
pub(super) struct Greeting {
    pub(super) introduction: Introduction,
    pub(super) names_every_place: bool,
}

impl Introduction {
    pub(super) fn names(&self, place: SocketAddr) -> bool {
        self.own_places.contains(&place)
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) struct PacketNote {
    pub(super) way_number: u8,
    pub(super) arriving_ways: ArrivingWays,
}

pub(super) enum DoorMessage {
    Greeting(Greeting),
    Answer(Introduction),
    Packet { note: PacketNote, packet: Vec<u8> },
}

pub(super) fn write_greeting(
    introduction: &Introduction,
    longest_letter: usize,
) -> Vec<u8> {
    write_padded(GREETING_KIND, introduction, longest_letter)
}

pub(super) fn write_answer(
    introduction: &Introduction,
    longest_letter: usize,
) -> Vec<u8> {
    write_padded(ANSWER_KIND, introduction, longest_letter)
}

fn write_padded(
    kind: u8,
    introduction: &Introduction,
    longest_letter: usize,
) -> Vec<u8> {
    let mut contents = [&[kind], introduction.challenge.as_slice()].concat();
    let letter_length = longest_letter.min(LETTER_LENGTH);
    let padded_length = letter_length
        .saturating_sub(SEAL_LENGTH)
        .max(contents.len());
    let place_limit = (padded_length - contents.len()) / PLACE_LENGTH;
    for place in introduction.own_places.iter().take(place_limit) {
        contents.extend(write_place(*place));
    }
    contents.resize(padded_length, 0);
    contents
}

fn write_place(place: SocketAddr) -> Vec<u8> {
    let ip = match place.ip() {
        IpAddr::V4(ip) => ip.to_ipv6_mapped(),
        IpAddr::V6(ip) => ip,
    };
    [ip.octets().as_slice(), &place.port().to_be_bytes()].concat()
}

fn read_places(padded_places: &[u8]) -> Vec<SocketAddr> {
    let mut places = Vec::new();
    for [ip @ .., high, low] in padded_places.as_chunks::<PLACE_LENGTH>().0 {
        let port = u16::from_be_bytes([*high, *low]);
        if port == NO_PORT {
            break;
        }
        places.push(SocketAddr::new(IpAddr::from(*ip).to_canonical(), port));
    }
    places
}

pub(super) fn write_packet(note: PacketNote, packet: &[u8]) -> Vec<u8> {
    let mut arriving_bits = 0;
    for (way_number, is_arriving) in (0_u8..).zip(note.arriving_ways) {
        arriving_bits |= u8::from(is_arriving) << way_number;
    }
    [&[PACKET_KIND | note.way_number, arriving_bits], packet].concat()
}

pub(super) fn read_door_message(contents: &[u8]) -> Option<DoorMessage> {
    let (kind, rest) = contents.split_first()?;
    if kind & PACKET_KIND != 0 {
        let (arriving_bits, packet) = rest.split_first()?;
        return Some(DoorMessage::Packet {
            note: read_note(kind & !PACKET_KIND, *arriving_bits)?,
            packet: packet.to_vec(),
        });
    }

    let (challenge, padded_places) = rest.split_first_chunk()?;
    let own_places = read_places(padded_places);
    let has_room_left = own_places.len() < padded_places.len() / PLACE_LENGTH;
    let names_every_place = has_room_left && !own_places.is_empty();
    let introduction = Introduction {
        challenge: *challenge,
        own_places,
    };
    match *kind {
        GREETING_KIND => Some(DoorMessage::Greeting(Greeting {
            introduction,
            names_every_place,
        })),
        ANSWER_KIND => Some(DoorMessage::Answer(introduction)),
        _ => None,
    }
}

fn read_note(way_number: u8, arriving_bits: u8) -> Option<PacketNote> {
    if usize::from(way_number) >= WAY_LIMIT {
        return None;
    }

    let mut arriving_ways = [false; WAY_LIMIT];
    for (position, is_arriving) in arriving_ways.iter_mut().enumerate() {
        *is_arriving = (arriving_bits >> position) & 1 == 1;
    }
    Some(PacketNote {
        way_number,
        arriving_ways,
    })
}
