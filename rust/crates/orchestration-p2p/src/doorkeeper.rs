mod arrivals;
mod delivery;
mod door_message;
mod greeting_times;
mod known_list;
mod known_peer;
mod letter;
mod packet_times;
mod peer_clock;
mod questions;
mod steady_clock;
mod way_arrivals;
mod way_proof;
mod ways;

pub(crate) use arrivals::LARGEST_DATAGRAM;
pub use letter::{Arrival, Letter, Route};

use std::collections::{BTreeMap, BTreeSet};
use std::net::SocketAddr;

use orchestration_core::peer_address::{
    ENDPOINT_PUBLIC_KEY_LENGTH, PeerAddress,
};
use orchestration_security::random_source::random_bytes;

use crate::doorkeeper::door_message::{
    CHALLENGE_LENGTH, Challenge, Introduction, LETTER_LENGTH, PacketNote,
    write_greeting, write_packet,
};
use crate::doorkeeper::known_peer::KnownPeer;
use crate::doorkeeper::questions::{Question, Reason};
use crate::doorkeeper::steady_clock::{Moment, SteadyClock};
use crate::endpoint_keys::EndpointKeys;
use crate::inner_address::{inner_address_of, is_courier_place};
use crate::peer_error::PeerError;
use crate::sealed_datagram::{SECOND, SendTime};

const COPY_LIMIT: SendTime = SECOND;
const LARGEST_CLOCK_STEP: SendTime = SECOND;

#[derive(Clone, Copy, Debug)]
struct Inquiry {
    inner_address: SocketAddr,
    route: Route,
    reason: Reason,
    longest_letter: usize,
    unanswered_challenge: Option<Challenge>,
}

#[derive(Debug)]
pub struct Doorkeeper {
    keys: EndpointKeys,
    own_places: Vec<SocketAddr>,
    peers: BTreeMap<SocketAddr, KnownPeer>,
    last_send_time: SendTime,
    opened_at: SendTime,
    removed_at: BTreeMap<SocketAddr, SendTime>,
    steady_clock: SteadyClock,
}

impl Doorkeeper {
    #[must_use]
    pub fn new(keys: EndpointKeys, opened_at: SendTime) -> Self {
        Self {
            keys,
            own_places: Vec::new(),
            peers: BTreeMap::new(),
            last_send_time: SendTime::MIN,
            opened_at,
            removed_at: BTreeMap::new(),
            steady_clock: SteadyClock::new(opened_at),
        }
    }

    pub fn stand_at(&mut self, own_places: Vec<SocketAddr>) {
        self.own_places = own_places;
    }

    pub fn keep_ways_to(&mut self, is_usable: impl Fn(SocketAddr) -> bool) {
        for peer in self.peers.values_mut() {
            peer.ways.keep_only(&is_usable);
        }
    }

    pub fn forget_courier_ways(&mut self) {
        self.keep_ways_to(|place| !is_courier_place(place));
        for peer in self.peers.values_mut() {
            peer.is_heard_by_courier = false;
        }
    }

    #[must_use]
    pub fn route_to(
        &self,
        endpoint_public_key: &[u8; ENDPOINT_PUBLIC_KEY_LENGTH],
    ) -> Option<Route> {
        self.peers
            .get(&inner_address_of(endpoint_public_key))?
            .ways
            .best()
    }

    #[must_use]
    pub fn uses_courier_to(
        &self,
        endpoint_public_key: &[u8; ENDPOINT_PUBLIC_KEY_LENGTH],
        now: SendTime,
    ) -> bool {
        let mut steady_clock = self.steady_clock;
        let now = steady_clock.read(now).steady_time;
        self.peers
            .get(&inner_address_of(endpoint_public_key))
            .is_some_and(|peer| {
                peer.is_heard_by_courier || peer.ways.use_courier(now)
            })
    }

    #[must_use]
    pub fn known_address(
        &self,
        endpoint_public_key: &[u8; ENDPOINT_PUBLIC_KEY_LENGTH],
    ) -> Option<PeerAddress> {
        self.peers
            .get(&inner_address_of(endpoint_public_key))
            .map(|peer| peer.address.clone())
    }

    #[must_use]
    pub fn places_of(
        &self,
        endpoint_public_key: &[u8; ENDPOINT_PUBLIC_KEY_LENGTH],
    ) -> BTreeSet<SocketAddr> {
        self.peers
            .get(&inner_address_of(endpoint_public_key))
            .map(|peer| peer.ways.list_places())
            .unwrap_or_default()
    }

    #[must_use]
    pub fn knows(
        &self,
        endpoint_public_key: &[u8; ENDPOINT_PUBLIC_KEY_LENGTH],
    ) -> bool {
        self.peers
            .contains_key(&inner_address_of(endpoint_public_key))
    }

    pub fn greet(
        &mut self,
        endpoint_public_key: &[u8; ENDPOINT_PUBLIC_KEY_LENGTH],
        place: SocketAddr,
        now: SendTime,
    ) -> Result<Option<Letter>, PeerError> {
        let route = Route {
            remote: place,
            local: None,
        };
        let inquiry = Inquiry {
            inner_address: inner_address_of(endpoint_public_key),
            route,
            reason: Reason::OwnChoice,
            longest_letter: LETTER_LENGTH,
            unanswered_challenge: None,
        };
        let now = self.steady_clock.read(now);
        self.ask(inquiry, now)
    }

    pub fn send_packet(
        &mut self,
        to: SocketAddr,
        packet: &[u8],
        now: SendTime,
    ) -> Result<Vec<Letter>, PeerError> {
        let now = self.steady_clock.read(now);
        let Some(peer) = self.peers.get_mut(&to) else {
            return Ok(Vec::new());
        };
        let arriving_ways = peer.way_arrivals.list(now.steady_time);

        let mut letters = Vec::new();
        let chosen_ways = peer.ways.choose_for_packet(now.steady_time);
        for (way_number, route) in chosen_ways {
            let note = PacketNote {
                way_number,
                arriving_ways,
            };
            let contents = write_packet(note, packet);
            let sent_at = self.next_send_time(now.clock_time);
            let peer = self.known_peer(to)?;
            letters.push(peer.write_letter(route, sent_at, &contents)?);
        }

        let peer = self.known_peer(to)?;
        for route in peer.ways.list_aging(now.steady_time) {
            let inquiry = Inquiry {
                inner_address: to,
                route,
                reason: Reason::OwnChoice,
                longest_letter: LETTER_LENGTH,
                unanswered_challenge: None,
            };
            letters.extend(self.ask(inquiry, now)?);
        }
        Ok(letters)
    }

    fn ask(
        &mut self,
        inquiry: Inquiry,
        now: Moment,
    ) -> Result<Option<Letter>, PeerError> {
        let Inquiry { route, reason, .. } = inquiry;
        let own_places = self.list_own_places(route);
        let sent_at = self.next_send_time(now.clock_time);
        let now = now.steady_time;
        let peer = self.known_peer(inquiry.inner_address)?;
        if !peer.questions.may_ask(route, reason, now) {
            return Ok(None);
        }

        let challenge = *random_bytes::<CHALLENGE_LENGTH>()?;
        peer.questions.note(Question {
            route,
            challenge,
            reason,
            asked_at: now,
            is_open: true,
            unanswered_challenge: inquiry.unanswered_challenge,
        });
        let introduction = Introduction {
            challenge,
            own_places,
        };
        let greeting = write_greeting(&introduction, inquiry.longest_letter);
        peer.write_letter(route, sent_at, &greeting).map(Some)
    }

    fn list_own_places(&self, route: Route) -> Vec<SocketAddr> {
        let mut own_places = self.own_places.clone();
        if let Some(called_place) = route.local
            && !own_places.contains(&called_place)
        {
            own_places.push(called_place);
        }
        own_places
    }

    fn known_peer(
        &mut self,
        inner_address: SocketAddr,
    ) -> Result<&mut KnownPeer, PeerError> {
        self.peers
            .get_mut(&inner_address)
            .ok_or(PeerError::UnknownPeer)
    }

    fn next_send_time(&mut self, now: SendTime) -> SendTime {
        let is_clock_corrected =
            self.last_send_time > now + LARGEST_CLOCK_STEP;
        self.last_send_time = if is_clock_corrected {
            now
        } else {
            now.max(self.last_send_time + 1)
        };
        self.last_send_time
    }
}
