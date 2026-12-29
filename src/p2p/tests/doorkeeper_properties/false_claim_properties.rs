use std::collections::{BTreeMap, BTreeSet};
use std::net::SocketAddr;

use orchestration_p2p::endpoint_keys::{DoorKey, EndpointKeys};
use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_p2p::peer_error::PeerError;
use orchestration_p2p::sealed_datagram::{SendTime, seal_datagram};
use proptest::prelude::*;

use crate::station::{
    MILLISECOND, SECOND, Station, any_place, any_start, any_two_secrets,
    exchange_letters, link, pair,
};

const TALK_CASES: u32 = 16;
const PACKET: [u8; 30] = [0x40; 30];
const EVERY_WAY_ARRIVES: [u8; 2] = [0x40, 0xff];
const PACKET_PAUSE: SendTime = 100 * MILLISECOND;
const PACKETS_PER_CLAIM: SendTime = 10;
const PACKET_COUNT: SendTime = 600;
const GRACE_PACKETS: SendTime = 250;
const MOST_FOREIGN_PLACES: usize = 5;

type PacketTimes = BTreeMap<SocketAddr, BTreeSet<SendTime>>;

struct HostileDevice {
    station: Station,
    claim_key: DoorKey,
    answers_questions: bool,
}

impl HostileDevice {
    fn meet(
        secrets: &[EndpointSecret; 2],
        home: &mut Station,
        place: SocketAddr,
    ) -> Result<Self, PeerError> {
        let mut station = Station::new(&secrets[0], place);
        pair(&mut station, home)?;
        let door_keys = EndpointKeys::from_secret(&secrets[0])
            .derive_door_keys(&home.address)?;
        Ok(Self {
            station,
            claim_key: door_keys.sending.clone(),
            answers_questions: false,
        })
    }

    fn write_claim(&self, now: SendTime) -> Result<Vec<u8>, PeerError> {
        let contents = [&EVERY_WAY_ARRIVES[..], &PACKET].concat();
        seal_datagram(&self.claim_key, now, &contents)
    }
}

fn hold_a_talk(
    hostile: &mut HostileDevice,
    home: &mut Station,
    start: SendTime,
) -> Result<PacketTimes, PeerError> {
    let mut packet_times = PacketTimes::new();
    for packet_number in 0..PACKET_COUNT {
        let now = start + packet_number * PACKET_PAUSE;
        if packet_number.is_multiple_of(PACKETS_PER_CLAIM) {
            let claim = hostile.write_claim(now)?;
            home.hear(&claim, hostile.station.place, now)?;
        }

        let letters = home.send(&hostile.station, &PACKET, now)?;
        for letter in &letters {
            let place = letter.route.remote;
            packet_times.entry(place).or_default().insert(packet_number);
        }
        if hostile.answers_questions {
            exchange_letters(home, &mut hostile.station, letters, now)?;
        }
    }
    Ok(packet_times)
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: TALK_CASES,
        max_shrink_iters: TALK_CASES,
        ..ProptestConfig::default()
    })]

    #[test]
    fn test_send_packet_property_words_of_a_device_flood_no_other_place(
        secrets in any_two_secrets(),
        [own_place, home_place] in [any_place(), any_place()],
        foreign_places in prop::collection::btree_set(
            any_place(),
            1..MOST_FOREIGN_PLACES,
        ),
        start in any_start(),
    ) {
        prop_assume!(!foreign_places.contains(&own_place));
        let mut home = Station::new(&secrets[1], home_place);
        let mut hostile =
            HostileDevice::meet(&secrets, &mut home, own_place)?;
        hostile.answers_questions = true;
        let mut now = start;
        for place in foreign_places.iter().chain([&own_place]) {
            now += SECOND;
            hostile.station.place = *place;
            let mut named_places = Vec::from_iter(foreign_places.clone());
            named_places.push(own_place);
            let greeting =
                hostile.station.greet_naming(named_places, &home, now)?;
            exchange_letters(
                &mut hostile.station,
                &mut home,
                vec![greeting],
                now,
            )?;
        }

        let packet_times = hold_a_talk(&mut hostile, &mut home, now)?;

        for place in &foreign_places {
            let last_packet =
                packet_times.get(place).and_then(BTreeSet::last);
            prop_assert!(last_packet < Some(&GRACE_PACKETS));
        }
        let own_packets = &packet_times[&own_place];
        for packet_number in GRACE_PACKETS..PACKET_COUNT {
            prop_assert!(own_packets.contains(&packet_number));
        }
    }

    #[test]
    fn test_send_packet_property_a_mute_place_gets_words_only_for_a_while(
        secrets in any_two_secrets(),
        [own_place, home_place] in [any_place(), any_place()],
        start in any_start(),
    ) {
        prop_assume!(own_place != home_place);
        let mut home = Station::new(&secrets[1], home_place);
        let mut hostile =
            HostileDevice::meet(&secrets, &mut home, own_place)?;
        link(&mut hostile.station, &mut home, start)?;

        hold_a_talk(&mut hostile, &mut home, start + SECOND)?;

        let now = start + SECOND + PACKET_COUNT * PACKET_PAUSE;
        let letters = home.send(&hostile.station, &PACKET, now)?;
        for letter in letters {
            prop_assert!(letter.datagram.len() > PACKET.len() * 4);
        }
    }
}
