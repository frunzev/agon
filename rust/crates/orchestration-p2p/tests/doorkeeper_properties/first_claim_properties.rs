use std::collections::BTreeSet;
use std::net::SocketAddr;

use orchestration_p2p::peer_error::PeerError;
use orchestration_p2p::sealed_datagram::SendTime;
use proptest::prelude::*;

use crate::station::{
    MILLISECOND, SECOND, STATION_CASES, Station, answer_unheard, any_place,
    any_start, link, meet_at, pair, places_of, take_letters, two_stations,
};

const PACKET: [u8; 30] = [0x40; 30];
const SETTLING_WORDS: usize = 8;
const WORD_PAUSE: SendTime = 100 * MILLISECOND;
const WAY_LIMIT: usize = 8;

fn talk_along(
    laptop: &mut Station,
    home: &mut Station,
    outer_place: SocketAddr,
    now: SendTime,
) -> Result<BTreeSet<SocketAddr>, PeerError> {
    let words = laptop.send(home, &PACKET, now)?;
    for word in &words {
        if word.route.remote == outer_place {
            home.hear(&word.datagram, laptop.place, now)?;
        }
    }
    for reply in home.send(laptop, &PACKET, now)? {
        laptop.hear(&reply.datagram, outer_place, now)?;
    }
    Ok(places_of(&words))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(STATION_CASES))]

    #[test]
    fn test_receive_property_a_strangers_answer_closes_no_other_question(
        (mut laptop, mut home) in two_stations(),
        stranger_places in prop::collection::btree_set(
            any_place(),
            1..WAY_LIMIT,
        ),
        start in any_start(),
    ) {
        prop_assume!(!stranger_places.contains(&home.place));
        pair(&mut laptop, &mut home)?;
        answer_unheard(&mut laptop, &mut home, start)?;
        let now = start + SECOND;
        let mut places = Vec::from_iter(stranger_places);
        places.push(home.place);
        let mut answers = Vec::new();
        for place in &places {
            let greeting =
                laptop.doorkeeper.greet(&home.key(), *place, now)?;
            let greeting = greeting.ok_or(PeerError::Unreachable)?;
            let heard = home.hear(&greeting.datagram, laptop.place, now)?;
            answers.push(take_letters(heard).remove(0));
        }

        for (answer, place) in answers.iter().zip(&places) {
            laptop.hear(&answer.datagram, *place, now)?;
        }

        prop_assert_eq!(laptop.knows_way_to(&home), Some(home.place));
    }

    #[test]
    fn test_greet_property_newcomers_push_out_no_working_way(
        (mut laptop, mut home) in two_stations(),
        outer_place in any_place(),
        newcomers in prop::collection::btree_set(
            any_place(),
            1..2 * WAY_LIMIT,
        ),
        start in any_start(),
    ) {
        prop_assume!(outer_place != home.place);
        prop_assume!(!newcomers.contains(&outer_place));
        prop_assume!(!newcomers.contains(&home.place));
        pair(&mut laptop, &mut home)?;
        let mut now = start;
        meet_at(&mut laptop, &mut home, outer_place, now)?;
        for _ in 0..SETTLING_WORDS {
            now += WORD_PAUSE;
            talk_along(&mut laptop, &mut home, outer_place, now)?;
        }

        for newcomer in newcomers {
            now += MILLISECOND;
            meet_at(&mut laptop, &mut home, newcomer, now)?;
            let reached =
                talk_along(&mut laptop, &mut home, outer_place, now)?;
            prop_assert!(reached.contains(&outer_place));
        }
    }

    #[test]
    fn test_receive_property_a_detour_takes_no_first_claim_away(
        (mut laptop, mut home) in two_stations(),
        [other_place, stranger_place] in [any_place(), any_place()],
        start in any_start(),
    ) {
        let true_place = laptop.place;
        prop_assume!(other_place != true_place);
        prop_assume!(stranger_place != true_place);
        prop_assume!(stranger_place != other_place);
        pair(&mut laptop, &mut home)?;
        laptop.doorkeeper.stand_at(vec![true_place, other_place]);
        link(&mut laptop, &mut home, start)?;
        let now = start + SECOND;
        meet_at(&mut home, &mut laptop, true_place, now)?;

        let question = home.greet(&laptop, now + SECOND)?;
        laptop.place = other_place;
        let heard =
            laptop.hear(&question.datagram, home.place, now + SECOND)?;
        let answer = take_letters(heard).remove(0);
        laptop.place = true_place;
        home.hear(&answer.datagram, true_place, now + SECOND)?;
        meet_at(&mut home, &mut laptop, stranger_place, now + 2 * SECOND)?;

        prop_assert_eq!(home.knows_way_to(&laptop), Some(true_place));
    }
}
