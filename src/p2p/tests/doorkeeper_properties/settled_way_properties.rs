use std::collections::BTreeSet;
use std::net::SocketAddr;

use orchestration_p2p::doorkeeper::Letter;
use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_p2p::peer_error::PeerError;
use orchestration_p2p::sealed_datagram::SendTime;
use proptest::prelude::*;

use crate::station::{
    MILLISECOND, MINUTE, SECOND, STATION_CASES, Station, any_place, any_start,
    any_two_secrets, link, pair, places_of,
};

const PACKET: [u8; 30] = [0x40; 30];
const QUICK_PAUSE: SendTime = 20 * MILLISECOND;
const SLOW_PAUSE: SendTime = SECOND / 2;
const SETTLING_WORDS: usize = 8;
const WORDS_BEYOND_EVERY_MEMORY: usize = 16;

struct Pair {
    laptop: Station,
    home: Station,
    now: SendTime,
}

impl Pair {
    fn meet(
        secrets: &[EndpointSecret; 2],
        laptop_place: SocketAddr,
        home_places: &BTreeSet<SocketAddr>,
        start: SendTime,
    ) -> Result<Self, PeerError> {
        let opened_at = start - MINUTE;
        let mut laptop =
            Station::open_at(&secrets[0], laptop_place, opened_at);
        let mut home = Station::open_at(&secrets[1], laptop_place, opened_at);
        pair(&mut laptop, &mut home)?;
        home.doorkeeper
            .stand_at(Vec::from_iter(home_places.iter().copied()));
        let mut two = Self {
            laptop,
            home,
            now: start,
        };
        for place in home_places {
            two.link_at(*place)?;
        }
        Ok(two)
    }

    fn link_at(&mut self, home_place: SocketAddr) -> Result<(), PeerError> {
        self.now += QUICK_PAUSE;
        self.home.place = home_place;
        link(&mut self.laptop, &mut self.home, self.now)
    }

    fn talk(
        &mut self,
        word_count: usize,
        pause: SendTime,
    ) -> Result<(), PeerError> {
        for _ in 0..word_count {
            self.now += pause;
            self.say_to_home()?;
            self.reply_from_home()?;
        }
        Ok(())
    }

    fn say_to_home(&mut self) -> Result<BTreeSet<SocketAddr>, PeerError> {
        let words = self.laptop.send(&self.home, &PACKET, self.now)?;
        for word in &words {
            if word.route.remote == self.home.place {
                let from = self.laptop.place;
                self.home.hear(&word.datagram, from, self.now)?;
            }
        }
        Ok(places_of(&words))
    }

    fn reply_from_home(&mut self) -> Result<Vec<Letter>, PeerError> {
        let replies = self.home.send(&self.laptop, &PACKET, self.now)?;
        self.hear_from_home(&replies)?;
        Ok(replies)
    }

    fn hear_from_home(&mut self, replies: &[Letter]) -> Result<(), PeerError> {
        for reply in replies {
            let from = self.home.place;
            self.laptop.hear(&reply.datagram, from, self.now)?;
        }
        Ok(())
    }
}

fn any_home_places() -> impl Strategy<Value = BTreeSet<SocketAddr>> {
    prop::collection::btree_set(any_place(), 2..6)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(STATION_CASES))]

    #[test]
    fn test_send_packet_property_a_road_that_dies_one_way_is_left(
        secrets in any_two_secrets(),
        laptop_place in any_place(),
        home_places in any_home_places(),
        start in any_start(),
    ) {
        let mut two = Pair::meet(&secrets, laptop_place, &home_places, start)?;
        two.talk(SETTLING_WORDS, QUICK_PAUSE)?;
        prop_assert_eq!(two.say_to_home()?.len(), 1);

        for _ in 0..WORDS_BEYOND_EVERY_MEMORY {
            two.now += SLOW_PAUSE;
            two.reply_from_home()?;
        }

        prop_assert_eq!(two.say_to_home()?, home_places);
    }

    #[test]
    fn test_receive_property_an_overtaken_report_changes_no_way(
        secrets in any_two_secrets(),
        laptop_place in any_place(),
        home_places in any_home_places(),
        start in any_start(),
    ) {
        let mut two = Pair::meet(&secrets, laptop_place, &home_places, start)?;
        let blank_report = two.reply_from_home()?;
        two.talk(SETTLING_WORDS, QUICK_PAUSE)?;
        let used_places = BTreeSet::from([two.home.place]);
        prop_assert_eq!(&two.say_to_home()?, &used_places);

        two.hear_from_home(&blank_report)?;

        prop_assert_eq!(two.say_to_home()?, used_places);
    }

    #[test]
    fn test_greet_property_asking_again_keeps_a_way_in_use(
        secrets in any_two_secrets(),
        laptop_place in any_place(),
        home_places in any_home_places(),
        call_count in 1..5,
        start in any_start(),
    ) {
        let mut two = Pair::meet(&secrets, laptop_place, &home_places, start)?;
        two.talk(SETTLING_WORDS, QUICK_PAUSE)?;
        let used_place = two.home.place;

        for _ in 0..call_count {
            two.now += SLOW_PAUSE;
            two.link_at(used_place)?;
            let reached = two.say_to_home()?;
            prop_assert_eq!(reached, BTreeSet::from([used_place]));
        }
    }

    #[test]
    fn test_receive_property_a_way_settles_again_after_a_clock_correction(
        secrets in any_two_secrets(),
        laptop_place in any_place(),
        home_places in any_home_places(),
        clock_error in 20 * SECOND..4 * MINUTE,
        start in any_start(),
    ) {
        let start = start + clock_error;
        let mut two = Pair::meet(&secrets, laptop_place, &home_places, start)?;
        two.talk(SETTLING_WORDS, QUICK_PAUSE)?;

        two.now -= clock_error;
        let used_place = two.home.place;
        two.link_at(used_place)?;
        two.talk(WORDS_BEYOND_EVERY_MEMORY, SLOW_PAUSE)?;

        prop_assert_eq!(two.say_to_home()?, BTreeSet::from([used_place]));
    }
}
