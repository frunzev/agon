use std::collections::{BTreeMap, BTreeSet};
use std::net::SocketAddr;

use orchestration_p2p::doorkeeper::{Arrival, Letter, Route};
use orchestration_p2p::peer_error::PeerError;
use orchestration_p2p::sealed_datagram::SendTime;

use crate::station::{Station, take_letters};

pub const LAPTOP: usize = 0;
pub const HOME: usize = 1;
const PACKET_LENGTH: usize = 100;
const PACKET_DATAGRAM_LENGTH: usize = PACKET_LENGTH + 32;
const PACKET_START: u8 = 0x40;

pub type HeardPackets = BTreeMap<(usize, SendTime), SendTime>;

#[derive(Clone, Copy, Debug)]
pub struct Roads {
    pub straight: SendTime,
    pub home_to_thief: SendTime,
    pub thief_to_laptop: SendTime,
}

#[derive(Clone, Debug, Default)]
pub struct Gang {
    pub places: Vec<SocketAddr>,
    pub copies_per_letter: usize,
    pub relays_letters: bool,
    pub forwarding_pause: Option<SendTime>,
}

#[derive(Debug)]
pub struct Resident {
    pub station: Station,
    pub places: Vec<SocketAddr>,
    pub inner_places: Vec<SocketAddr>,
    pub ahead: SendTime,
}

impl Resident {
    pub fn new(mut station: Station, places: Vec<SocketAddr>) -> Self {
        station.doorkeeper.stand_at(places.clone());
        Self {
            station,
            inner_places: places.clone(),
            places,
            ahead: 0,
        }
    }

    pub fn move_behind_translator(
        &mut self,
        place: SocketAddr,
        inner_place: SocketAddr,
    ) {
        self.places = vec![place];
        self.inner_places = vec![inner_place];
    }
}

#[derive(Debug)]
struct Parcel {
    datagram: Vec<u8>,
    from: SocketAddr,
    to: SocketAddr,
}

#[derive(Debug)]
pub struct PostTown {
    pub residents: [Resident; 2],
    pub roads: Roads,
    pub gang: Gang,
    pub packets_to_gang: usize,
    pub losses: Vec<bool>,
    pub heard: HeardPackets,
    parcels: BTreeMap<(SendTime, usize), Parcel>,
    forwarded_at: BTreeMap<SocketAddr, SendTime>,
    posted_count: usize,
    parcel_count: usize,
}

impl PostTown {
    pub fn new(residents: [Resident; 2], roads: Roads) -> Self {
        Self {
            residents,
            roads,
            gang: Gang::default(),
            packets_to_gang: 0,
            losses: vec![false],
            heard: HeardPackets::new(),
            parcels: BTreeMap::new(),
            forwarded_at: BTreeMap::new(),
            posted_count: 0,
            parcel_count: 0,
        }
    }

    pub fn call(
        &mut self,
        caller: usize,
        now: SendTime,
    ) -> Result<(), PeerError> {
        let listener = &self.residents[1 - caller];
        let listener_key = listener.station.key();
        let called_places = listener.places.clone();
        let caller_side = &mut self.residents[caller];
        let own_places = caller_side.inner_places.clone();
        let time = now + caller_side.ahead;
        let doorkeeper = &mut caller_side.station.doorkeeper;
        doorkeeper.stand_at(own_places);

        let mut greetings = Vec::new();
        for place in called_places {
            greetings.extend(doorkeeper.greet(&listener_key, place, time)?);
        }
        self.post(caller, greetings, now);
        Ok(())
    }

    pub fn talk(
        &mut self,
        speaker: usize,
        now: SendTime,
    ) -> Result<(), PeerError> {
        let mut packet = vec![PACKET_START; PACKET_LENGTH];
        packet[1..=now.to_be_bytes().len()]
            .copy_from_slice(&now.to_be_bytes());
        let [laptop, home] = &mut self.residents;
        let letters = if speaker == LAPTOP {
            let time = now + laptop.ahead;
            laptop.station.send(&home.station, &packet, time)?
        } else {
            let time = now + home.ahead;
            home.station.send(&laptop.station, &packet, time)?
        };
        self.post(speaker, letters, now);
        Ok(())
    }

    pub fn deliver_until(&mut self, end: SendTime) -> Result<(), PeerError> {
        while let Some((now, _)) = self.parcels.keys().next().copied()
            && now <= end
            && let Some((_, parcel)) = self.parcels.pop_first()
        {
            self.hand_over(&parcel, now)?;
        }
        Ok(())
    }

    fn hand_over(
        &mut self,
        parcel: &Parcel,
        now: SendTime,
    ) -> Result<(), PeerError> {
        let mut reader = LAPTOP;
        if self.residents[HOME].places.contains(&parcel.to) {
            reader = HOME;
        }
        let resident = &mut self.residents[reader];
        let mut own_places = resident.places.iter();
        let Some(position) = own_places.position(|own| *own == parcel.to)
        else {
            return Ok(());
        };
        let route = Route {
            remote: parcel.from,
            local: Some(resident.inner_places[position]),
        };
        let time = now + resident.ahead;
        let doorkeeper = &mut resident.station.doorkeeper;
        let arrival = doorkeeper.receive(&parcel.datagram, route, time)?;
        if let Arrival::Packet { contents, .. } = &arrival
            && let Some(said_at) = contents[1..].first_chunk()
        {
            let said_at = SendTime::from_be_bytes(*said_at);
            self.heard.entry((reader, said_at)).or_insert(now);
        }
        self.post(reader, take_letters(arrival), now);
        Ok(())
    }

    fn post(&mut self, writer: usize, letters: Vec<Letter>, now: SendTime) {
        for letter in letters {
            let from = self.choose_source(writer, &letter);
            let to = letter.route.remote;
            let reader_places = &self.residents[1 - writer].places;
            let relayed_to = reader_places[0];
            let is_straight = reader_places.contains(&to);

            self.posted_count += 1;
            let loss_position = self.posted_count % self.losses.len();
            if is_straight && !self.losses[loss_position] {
                let arrives_at = now + self.roads.straight;
                self.send_off(arrives_at, letter.datagram.clone(), from, to);
            }

            let detour = self.roads.home_to_thief + self.roads.thief_to_laptop;
            let thieves = if is_straight {
                self.choose_copying_thieves()
            } else {
                Vec::from_iter(self.find_relaying_thief(&letter, now))
            };
            for thief in thieves {
                let copy = letter.datagram.clone();
                self.send_off(now + detour, copy, thief, relayed_to);
            }
        }
    }

    fn choose_copying_thieves(&self) -> Vec<SocketAddr> {
        let gang = &self.gang;
        let first_copy = self.posted_count * gang.copies_per_letter;
        let all_places = gang.places.iter().copied().cycle();
        all_places
            .skip(first_copy % gang.places.len().max(1))
            .take(gang.copies_per_letter)
            .collect()
    }

    fn find_relaying_thief(
        &mut self,
        letter: &Letter,
        now: SendTime,
    ) -> Option<SocketAddr> {
        let thief = letter.route.remote;
        if !self.gang.places.contains(&thief) {
            return None;
        }
        let is_relayed = if letter.datagram.len() == PACKET_DATAGRAM_LENGTH {
            self.packets_to_gang += 1;
            self.forwards_packet_of(thief, now)
        } else {
            self.gang.relays_letters
        };
        is_relayed.then_some(thief)
    }

    fn forwards_packet_of(
        &mut self,
        thief: SocketAddr,
        now: SendTime,
    ) -> bool {
        let Some(pause) = self.gang.forwarding_pause else {
            return false;
        };
        let last_forwarded_at = self.forwarded_at.entry(thief).or_default();
        if now - *last_forwarded_at < pause {
            return false;
        }
        *last_forwarded_at = now;
        true
    }

    fn send_off(
        &mut self,
        arrives_at: SendTime,
        datagram: Vec<u8>,
        from: SocketAddr,
        to: SocketAddr,
    ) {
        self.parcel_count += 1;
        let parcel = Parcel { datagram, from, to };
        self.parcels.insert((arrives_at, self.parcel_count), parcel);
    }

    fn choose_source(&self, writer: usize, letter: &Letter) -> SocketAddr {
        let resident = &self.residents[writer];
        let places = &resident.places;
        for (place, inner_place) in places.iter().zip(&resident.inner_places) {
            if Some(*inner_place) == letter.route.local {
                return *place;
            }
        }
        places[usize::from(letter.route.remote.port()) % places.len()]
    }

    pub fn list_unheard(
        &self,
        reader: usize,
        said: &BTreeSet<SendTime>,
    ) -> Vec<SendTime> {
        let mut unheard = Vec::new();
        for said_at in said {
            if !self.heard.contains_key(&(reader, *said_at)) {
                unheard.push(*said_at);
            }
        }
        unheard
    }
}
