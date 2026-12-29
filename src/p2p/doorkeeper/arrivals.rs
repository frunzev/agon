use std::net::SocketAddr;

use crate::doorkeeper::delivery::Delivery;
use crate::doorkeeper::door_message::{
    Challenge, DoorMessage, Greeting, Introduction, NOTE_LENGTH, PacketNote,
    read_door_message, write_answer,
};
use crate::doorkeeper::packet_times::Freshness;
use crate::doorkeeper::peer_clock::Belief;
use crate::doorkeeper::questions::Reason;
use crate::doorkeeper::way_proof::WayProof;
use crate::doorkeeper::{Arrival, Doorkeeper, Inquiry, Letter, Route};
use crate::inner_address::is_courier_place;
use crate::link_encryption::LARGEST_PACKET;
use crate::peer_error::PeerError;
use crate::sealed_datagram::{SEAL_LENGTH, SECOND, SendTime, read_send_time};

const CLOCK_TOLERANCE: SendTime = 5 * 60 * SECOND;
pub(crate) const LARGEST_DATAGRAM: usize =
    SEAL_LENGTH + NOTE_LENGTH + LARGEST_PACKET as usize;

impl Doorkeeper {
    pub fn receive(
        &mut self,
        datagram: &[u8],
        route: Route,
        now: SendTime,
    ) -> Result<Arrival, PeerError> {
        let received_at = self.steady_clock.read(now);
        if datagram.len() > LARGEST_DATAGRAM {
            return Ok(Arrival::Ignored);
        }
        let Some(sent_at) = read_send_time(datagram) else {
            return Ok(Arrival::Ignored);
        };
        if sent_at.abs_diff(now) > CLOCK_TOLERANCE {
            return Ok(Arrival::Ignored);
        }
        let Some((sender, message)) = self.open_message(datagram) else {
            return Ok(Arrival::Ignored);
        };

        let delivery = Delivery {
            sender,
            route,
            datagram_length: datagram.len(),
            sent_at,
            received_at,
        };
        match message {
            DoorMessage::Greeting(greeting) => {
                self.answer_greeting(&greeting, delivery)
            }
            DoorMessage::Answer(introduction) => {
                self.accept_answer(&introduction, delivery)
            }
            DoorMessage::Packet { note, packet } => {
                self.pass_packet(note, packet, delivery)
            }
        }
    }

    fn open_message(
        &self,
        datagram: &[u8],
    ) -> Option<(SocketAddr, DoorMessage)> {
        for (inner_address, peer) in &self.peers {
            if let Some(contents) = peer.open(datagram) {
                let message = read_door_message(&contents)?;
                return Some((*inner_address, message));
            }
        }
        None
    }

    fn answer_greeting(
        &mut self,
        greeting: &Greeting,
        delivery: Delivery,
    ) -> Result<Arrival, PeerError> {
        let Delivery { route, sent_at, .. } = delivery;
        let introduction = &greeting.introduction;
        let now = delivery.received_at.steady_time;
        let peer = self.known_peer(delivery.sender)?;
        let belief = peer.clock.judge(sent_at, delivery.received_at);
        if belief == Belief::Checked && greeting.names_every_place {
            let current_places = &introduction.own_places;
            peer.ways.forget_left_places(current_places, sent_at);
        }
        let expected_reason = if peer.is_own_choice(route.remote, now) {
            Some(Reason::OwnChoice)
        } else if introduction.names(route.remote)
            || peer.is_own_courier(route.remote)
        {
            Some(Reason::ExpectedPlace)
        } else {
            None
        };

        let Some(reason) = expected_reason else {
            return self.judge_unexpected(introduction, belief, delivery);
        };
        let greeting_times = &mut peer.greeting_times;
        let freshness = greeting_times.note_expected(sent_at, route, now);
        if freshness == Freshness::Late {
            return Ok(Arrival::Ignored);
        }

        let is_called_now = peer.questions.is_choice(route.remote, now);
        if belief != Belief::Checked && !is_called_now {
            return self.ask_before_answering(
                introduction.challenge,
                Reason::ExpectedPlace,
                delivery,
            );
        }
        self.answer(introduction, belief, reason, delivery)
    }

    fn judge_unexpected(
        &mut self,
        introduction: &Introduction,
        belief: Belief,
        delivery: Delivery,
    ) -> Result<Arrival, PeerError> {
        if belief == Belief::Refused {
            return Ok(Arrival::Ignored);
        }
        let Delivery { route, sent_at, .. } = delivery;
        let now = delivery.received_at.steady_time;
        let peer = self.known_peer(delivery.sender)?;
        let greeting_times = &mut peer.greeting_times;
        let freshness = greeting_times.note_unexpected(sent_at, route, now);
        if freshness == Freshness::Late {
            return Ok(Arrival::Ignored);
        }

        let reason = Reason::for_unexpected(freshness);
        if belief != Belief::Checked {
            let challenge = introduction.challenge;
            return self.ask_before_answering(challenge, reason, delivery);
        }
        self.answer(introduction, belief, reason, delivery)
    }

    fn answer(
        &mut self,
        introduction: &Introduction,
        belief: Belief,
        reason: Reason,
        delivery: Delivery,
    ) -> Result<Arrival, PeerError> {
        let answer = self.write_answer_to(introduction.challenge, delivery)?;
        let now = delivery.received_at.steady_time;
        let peer = self.known_peer(delivery.sender)?;
        let is_settled = belief == Belief::Checked
            && peer.ways.note_heard(delivery.route, now);

        let mut letters = vec![answer];
        if !is_settled {
            let inquiry = delivery.inquire(reason);
            letters.extend(self.ask(inquiry, delivery.received_at)?);
        }
        Ok(Arrival::Replies(letters))
    }

    fn ask_before_answering(
        &mut self,
        challenge: Challenge,
        reason: Reason,
        delivery: Delivery,
    ) -> Result<Arrival, PeerError> {
        let inquiry = Inquiry {
            unanswered_challenge: Some(challenge),
            ..delivery.inquire(reason)
        };
        self.reply_with_question(inquiry, delivery)
    }

    fn write_answer_to(
        &mut self,
        challenge: Challenge,
        delivery: Delivery,
    ) -> Result<Letter, PeerError> {
        let route = delivery.route;
        let own_introduction = Introduction {
            challenge,
            own_places: Vec::from_iter(route.local),
        };
        let answer = write_answer(&own_introduction, delivery.datagram_length);
        let answered_at = self.next_send_time(delivery.received_at.clock_time);
        let peer = self.known_peer(delivery.sender)?;
        peer.write_letter(route, answered_at, &answer)
    }

    fn accept_answer(
        &mut self,
        introduction: &Introduction,
        delivery: Delivery,
    ) -> Result<Arrival, PeerError> {
        let route = delivery.route;
        let now = delivery.received_at.steady_time;
        let peer = self.known_peer(delivery.sender)?;
        let settled_question = peer.questions.settle(route, introduction, now);
        let Some(settled_question) = settled_question else {
            return Ok(Arrival::Ignored);
        };

        let proof = WayProof {
            route,
            peer_place: introduction.own_places.first().copied(),
            answered_at: delivery.sent_at,
        };
        peer.trust_way(proof, now);
        let endpoint_public_key = peer.address.endpoint_public_key;
        let answer = settled_question
            .unanswered_challenge
            .map(|challenge| self.write_answer_to(challenge, delivery))
            .transpose()?;
        Ok(Arrival::Reached {
            endpoint_public_key,
            answer,
        })
    }

    fn pass_packet(
        &mut self,
        note: PacketNote,
        packet: Vec<u8>,
        delivery: Delivery,
    ) -> Result<Arrival, PeerError> {
        let Delivery { route, sent_at, .. } = delivery;
        let now = delivery.received_at.steady_time;
        let peer = self.known_peer(delivery.sender)?;
        let belief = peer.clock.judge(sent_at, delivery.received_at);
        let is_own_choice = peer.is_own_choice(route.remote, now);
        if belief != Belief::Checked {
            if is_own_choice {
                let inquiry =
                    delivery.inquire_at_length(Reason::ExpectedPlace);
                return self.reply_with_question(inquiry, delivery);
            }
            return Ok(Arrival::Ignored);
        }

        let freshness = peer.packet_times.note(sent_at, now);
        if freshness == Freshness::Newest {
            peer.ways.note_arriving(note.arriving_ways, now);
        }
        let mut question = None;
        if freshness != Freshness::Late {
            peer.way_arrivals.note(note.way_number, now);
            peer.is_heard_by_courier = is_courier_place(route.remote);
            if !peer.ways.note_heard(route, now) {
                let mut reason = None;
                if is_own_choice {
                    reason = Some(Reason::OwnChoice);
                } else if !peer.clock.has_doubted(sent_at) {
                    reason = Some(Reason::for_unexpected(freshness));
                }
                if let Some(reason) = reason {
                    let inquiry = delivery.inquire_at_length(reason);
                    question = self.ask(inquiry, delivery.received_at)?;
                }
            }
        }
        Ok(Arrival::Packet {
            from: delivery.sender,
            contents: packet,
            question,
        })
    }

    fn reply_with_question(
        &mut self,
        inquiry: Inquiry,
        delivery: Delivery,
    ) -> Result<Arrival, PeerError> {
        let question = self.ask(inquiry, delivery.received_at)?;
        Ok(question.map_or(Arrival::Ignored, |question| {
            Arrival::Replies(vec![question])
        }))
    }
}
