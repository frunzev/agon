use std::net::SocketAddr;

use orchestration_p2p::doorkeeper::{Arrival, Letter};
use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_p2p::peer_error::PeerError;
use orchestration_p2p::sealed_datagram::SendTime;

use crate::station::{Station, open_stations, take_letters};

pub struct Clocked {
    pub station: Station,
    pub ahead: SendTime,
    pub behind: SendTime,
}

impl Clocked {
    pub fn right(station: Station) -> Self {
        Self {
            station,
            ahead: 0,
            behind: 0,
        }
    }

    pub fn time(&self, now: SendTime) -> SendTime {
        now + self.ahead - self.behind
    }

    pub fn hear(
        &mut self,
        datagram: &[u8],
        from: SocketAddr,
        now: SendTime,
    ) -> Result<Arrival, PeerError> {
        self.station.hear(datagram, from, self.time(now))
    }
}

fn exchange(
    writer: &mut Clocked,
    reader: &mut Clocked,
    letters: Vec<Letter>,
    now: SendTime,
) -> Result<bool, PeerError> {
    let mut is_reached = false;
    let mut to_reader = letters;
    while !to_reader.is_empty() {
        let mut to_writer = Vec::new();
        for letter in to_reader {
            if letter.route.remote == reader.station.place {
                let from = writer.station.place;
                let arrival = reader.hear(&letter.datagram, from, now)?;
                to_writer.extend(take_letters(arrival));
            }
        }
        to_reader = Vec::new();
        for letter in to_writer {
            if letter.route.remote == writer.station.place {
                let from = reader.station.place;
                let arrival = writer.hear(&letter.datagram, from, now)?;
                is_reached |= matches!(arrival, Arrival::Reached { .. });
                to_reader.extend(take_letters(arrival));
            }
        }
    }
    Ok(is_reached)
}

pub fn call(
    caller: &mut Clocked,
    listener: &mut Clocked,
    now: SendTime,
) -> Result<bool, PeerError> {
    let time = caller.time(now);
    let greeting = caller.station.greet(&listener.station, time)?;
    exchange(caller, listener, vec![greeting], now)
}

pub fn is_heard(
    speaker: &mut Clocked,
    listener: &mut Clocked,
    packet: &[u8],
    now: SendTime,
) -> Result<bool, PeerError> {
    let time = speaker.time(now);
    let letters = speaker.station.send(&listener.station, packet, time)?;
    let mut is_heard = false;
    let mut questions = Vec::new();
    for letter in letters {
        if letter.route.remote == listener.station.place {
            let from = speaker.station.place;
            let arrival = listener.hear(&letter.datagram, from, now)?;
            is_heard |= matches!(arrival, Arrival::Packet { .. });
            questions.extend(take_letters(arrival));
        }
    }
    exchange(listener, speaker, questions, now)?;
    Ok(is_heard)
}

pub fn open_two(
    secrets: &[EndpointSecret; 2],
    places: [SocketAddr; 2],
    opened_at: SendTime,
) -> Result<[Clocked; 2], PeerError> {
    let stations = open_stations(secrets, places, opened_at)?;
    Ok(stations.map(Clocked::right))
}
