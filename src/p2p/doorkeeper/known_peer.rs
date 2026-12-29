use std::net::SocketAddr;

use orchestration_core::peer_address::PeerAddress;

use crate::doorkeeper::greeting_times::GreetingTimes;
use crate::doorkeeper::packet_times::PacketTimes;
use crate::doorkeeper::peer_clock::PeerClock;
use crate::doorkeeper::questions::Questions;
use crate::doorkeeper::way_arrivals::WayArrivals;
use crate::doorkeeper::way_proof::WayProof;
use crate::doorkeeper::ways::Ways;
use crate::doorkeeper::{Letter, Route};
use crate::endpoint_keys::DoorKeys;
use crate::inner_address::courier_place_of;
use crate::peer_error::PeerError;
use crate::sealed_datagram::{SendTime, open_datagram, seal_datagram};

#[derive(Debug)]
pub(super) struct KnownPeer {
    pub(super) address: PeerAddress,
    pub(super) ways: Ways,
    pub(super) questions: Questions,
    pub(super) greeting_times: GreetingTimes,
    pub(super) packet_times: PacketTimes,
    pub(super) way_arrivals: WayArrivals,
    pub(super) clock: PeerClock,
    pub(super) is_heard_by_courier: bool,
    door_keys: Box<DoorKeys>,
}

impl KnownPeer {
    pub(super) fn new(
        address: PeerAddress,
        door_keys: Box<DoorKeys>,
        known_since: SendTime,
    ) -> Self {
        Self {
            address,
            ways: Ways::default(),
            questions: Questions::default(),
            greeting_times: GreetingTimes::default(),
            packet_times: PacketTimes::default(),
            way_arrivals: WayArrivals::default(),
            clock: PeerClock::new(known_since),
            is_heard_by_courier: false,
            door_keys,
        }
    }

    pub(super) fn open(&self, datagram: &[u8]) -> Option<Vec<u8>> {
        open_datagram(&self.door_keys.receiving, datagram)
    }

    pub(super) fn write_letter(
        &self,
        route: Route,
        sent_at: SendTime,
        contents: &[u8],
    ) -> Result<Letter, PeerError> {
        let datagram =
            seal_datagram(&self.door_keys.sending, sent_at, contents)?;
        Ok(Letter { route, datagram })
    }

    pub(super) fn trust_way(&mut self, proof: WayProof, now: SendTime) {
        self.ways.add_proven(proof, now);
        self.packet_times.forget_later_than(proof.answered_at);
        self.clock.note_checked(proof.answered_at, now);
    }

    pub(super) fn is_own_courier(&self, place: SocketAddr) -> bool {
        place == courier_place_of(&self.address.courier_public_key)
    }

    pub(super) fn is_own_choice(
        &self,
        place: SocketAddr,
        now: SendTime,
    ) -> bool {
        self.ways.list_places().contains(&place)
            || self.questions.is_choice(place, now)
    }
}
