use std::collections::BTreeSet;
use std::net::SocketAddr;

use orchestration_p2p::doorkeeper::Arrival;
use orchestration_p2p::inner_address::{courier_place_of, is_courier_place};
use orchestration_p2p::peer_error::PeerError;
use orchestration_p2p::sealed_datagram::SendTime;
use proptest::collection::vec;
use proptest::prelude::*;

use crate::station::{
    MILLISECOND, MINUTE, SECOND, STATION_CASES, Station, any_place, any_start,
    exchange_letters, link, pair, places_of, two_stations,
};

const PACKET: [u8; 30] = [0x40; 30];
const WORD_PAUSE: SendTime = 100 * MILLISECOND;
const SETTLING_WORDS: usize = 8;
const LONGEST_SILENCE: SendTime = MINUTE;
const LONGEST_PAUSE: SendTime = 5 * SECOND;

struct Homes {
    near_places: [SocketAddr; 2],
    is_network_dead: bool,
}

fn courier_place(station: &Station) -> SocketAddr {
    courier_place_of(&station.address.courier_public_key)
}

fn stand(station: &mut Station, near_place: SocketAddr, by_courier: bool) {
    station.place = if by_courier {
        courier_place(station)
    } else {
        near_place
    };
}

fn link_by_courier(
    laptop: &mut Station,
    home: &mut Station,
    homes: &Homes,
    now: SendTime,
) -> Result<(), PeerError> {
    let [laptop_place, home_place] = homes.near_places;
    stand(laptop, laptop_place, true);
    stand(home, home_place, true);
    let greeting = laptop.greet_naming(vec![laptop_place], home, now)?;
    exchange_letters(laptop, home, vec![greeting], now)?;
    stand(laptop, laptop_place, false);
    stand(home, home_place, false);
    Ok(())
}

fn tell(
    writer: &mut Station,
    reader: &mut Station,
    homes: &Homes,
    now: SendTime,
) -> Result<BTreeSet<SocketAddr>, PeerError> {
    let near_places = [writer.place, reader.place];
    let mut heard_at = BTreeSet::new();
    for letter in writer.send(reader, &PACKET, now)? {
        let by_courier = is_courier_place(letter.route.remote);
        if homes.is_network_dead && !by_courier {
            continue;
        }
        stand(writer, near_places[0], by_courier);
        stand(reader, near_places[1], by_courier);
        let arrival = reader.hear(&letter.datagram, writer.place, now)?;
        if matches!(arrival, Arrival::Packet { .. }) {
            heard_at.insert(reader.place);
        }
    }
    [writer.place, reader.place] = near_places;
    Ok(heard_at)
}

fn talk_until_settled(
    laptop: &mut Station,
    home: &mut Station,
    homes: &Homes,
    start: SendTime,
) -> Result<[BTreeSet<SocketAddr>; 2], PeerError> {
    let mut now = start;
    let mut heard_at = [BTreeSet::new(), BTreeSet::new()];
    for _ in 0..SETTLING_WORDS {
        now += WORD_PAUSE;
        heard_at = [
            tell(laptop, home, homes, now)?,
            tell(home, laptop, homes, now)?,
        ];
    }
    Ok(heard_at)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(STATION_CASES))]

    #[test]
    fn test_courier_place_of_property_no_real_place_is_taken_for_a_courier(
        public_key in any::<[u8; 32]>(),
        other_key in any::<[u8; 32]>(),
        real_place in any_place(),
    ) {
        prop_assume!(public_key != other_key);

        let place = courier_place_of(&public_key);

        prop_assert!(is_courier_place(place));
        prop_assert!(!is_courier_place(real_place));
        prop_assert_eq!(place, courier_place_of(&public_key));
        prop_assert_ne!(place, courier_place_of(&other_key));
    }

    #[test]
    fn test_send_packet_property_the_own_network_comes_before_the_courier(
        (mut laptop, mut home) in two_stations(),
        start in any_start(),
        is_courier_first in any::<bool>(),
    ) {
        let homes = Homes {
            near_places: [laptop.place, home.place],
            is_network_dead: false,
        };
        pair(&mut laptop, &mut home)?;
        let mut now = start;
        for by_courier in [is_courier_first, !is_courier_first] {
            now += MILLISECOND;
            if by_courier {
                link_by_courier(&mut laptop, &mut home, &homes, now)?;
            } else {
                link(&mut laptop, &mut home, now)?;
            }
        }

        let heard_at =
            talk_until_settled(&mut laptop, &mut home, &homes, now)?;

        let [laptop_place, home_place] = homes.near_places;
        let expected =
            [BTreeSet::from([home_place]), BTreeSet::from([laptop_place])];
        prop_assert_eq!(heard_at, expected);
        prop_assert_eq!(laptop.knows_way_to(&home), Some(home_place));
    }

    #[test]
    fn test_send_packet_property_the_courier_takes_over_a_dead_network(
        (mut laptop, mut home) in two_stations(),
        start in any_start(),
        silence in 0..LONGEST_SILENCE,
    ) {
        let homes = Homes {
            near_places: [laptop.place, home.place],
            is_network_dead: true,
        };
        pair(&mut laptop, &mut home)?;
        link(&mut laptop, &mut home, start)?;
        let later = start + SECOND + silence;
        link_by_courier(&mut laptop, &mut home, &homes, later)?;

        let heard_at =
            talk_until_settled(&mut laptop, &mut home, &homes, later)?;

        let expected = [
            BTreeSet::from([courier_place(&home)]),
            BTreeSet::from([courier_place(&laptop)]),
        ];
        prop_assert_eq!(heard_at, expected);
        let way = laptop.knows_way_to(&home);
        prop_assert_eq!(way, Some(courier_place(&home)));
    }

    #[test]
    fn test_uses_courier_to_property_no_carried_packet_stays_untold(
        (mut laptop, mut home) in two_stations(),
        start in any_start(),
        far_words in 1..=SETTLING_WORDS,
        pauses in vec(MILLISECOND..LONGEST_PAUSE, 1..4),
    ) {
        let homes = Homes {
            near_places: [laptop.place, home.place],
            is_network_dead: false,
        };
        pair(&mut laptop, &mut home)?;
        link_by_courier(&mut laptop, &mut home, &homes, start)?;
        let mut now = start;
        for _ in 0..far_words {
            now += WORD_PAUSE;
            tell(&mut laptop, &mut home, &homes, now)?;
            tell(&mut home, &mut laptop, &homes, now)?;
        }

        link(&mut laptop, &mut home, now)?;
        for pause in pauses {
            now += pause;
            let is_told = laptop.doorkeeper.uses_courier_to(&home.key(), now);
            let heard_at_home = tell(&mut laptop, &mut home, &homes, now)?;
            let is_carried = heard_at_home.into_iter().any(is_courier_place);
            prop_assert_eq!(is_carried, is_told);

            let heard_at_laptop = tell(&mut home, &mut laptop, &homes, now)?;
            let is_only_carried_back =
                heard_at_laptop == BTreeSet::from([courier_place(&laptop)]);
            if is_only_carried_back {
                let key = home.key();
                prop_assert!(laptop.doorkeeper.uses_courier_to(&key, now));
            }
        }
        let heard_at =
            talk_until_settled(&mut laptop, &mut home, &homes, now)?;
        let [laptop_place, home_place] = homes.near_places;
        let expected =
            [BTreeSet::from([home_place]), BTreeSet::from([laptop_place])];
        prop_assert_eq!(heard_at, expected);
        prop_assert_eq!(laptop.knows_way_to(&home), Some(home_place));
    }

    #[test]
    fn test_keep_ways_to_property_a_left_network_is_given_up_at_once(
        (mut laptop, mut home) in two_stations(),
        start in any_start(),
        packet_count in 1..=SETTLING_WORDS,
    ) {
        let homes = Homes {
            near_places: [laptop.place, home.place],
            is_network_dead: false,
        };
        pair(&mut laptop, &mut home)?;
        link(&mut laptop, &mut home, start)?;
        link_by_courier(&mut laptop, &mut home, &homes, start)?;
        let _heard_at =
            talk_until_settled(&mut laptop, &mut home, &homes, start)?;

        laptop.doorkeeper.keep_ways_to(is_courier_place);

        let far_home = courier_place(&home);
        prop_assert_eq!(laptop.knows_way_to(&home), Some(far_home));
        for _ in 0..packet_count {
            let letters = laptop.send(&home, &PACKET, start + SECOND)?;
            prop_assert_eq!(places_of(&letters), BTreeSet::from([far_home]));
        }
    }

    #[test]
    fn test_receive_property_a_foreign_courier_must_prove_the_way(
        (mut laptop, mut home) in two_stations(),
        foreign_key in any::<[u8; 32]>(),
        start in any_start(),
    ) {
        let near_place = laptop.place;
        pair(&mut laptop, &mut home)?;
        link(&mut laptop, &mut home, start)?;
        let now = start + SECOND;
        let letter = laptop.send_last(&home, &PACKET, now)?;

        let foreign_place = courier_place_of(&foreign_key);
        home.hear(&letter.datagram, foreign_place, now)?;

        let answers = home.send(&laptop, &PACKET, now)?;
        prop_assert_eq!(places_of(&answers), BTreeSet::from([near_place]));
    }
}
