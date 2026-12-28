use orchestration_p2p::doorkeeper::Arrival;
use orchestration_p2p::endpoint_keys::EndpointKeys;
use orchestration_p2p::inner_address::inner_address_of;
use orchestration_p2p::sealed_datagram::{
    SendTime, read_send_time, seal_datagram,
};
use proptest::prelude::*;

use crate::station::{
    MILLISECOND, SECOND, STATION_CASES, any_packet, any_place, any_start,
    any_two_secrets, link, open_stations, pair, two_stations,
};

const LARGEST_DRIFT: u64 = 10 * SECOND;
const LONGEST_PACKET: u16 = 1420;

fn any_unknown_kind() -> impl Strategy<Value = u8> {
    any::<u8>().prop_filter("this kind of letter has a meaning", |kind| {
        !matches!(kind, 1 | 2 | 0x40..=0x47)
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(STATION_CASES))]

    #[test]
    fn test_send_packet_property_it_arrives_unchanged_with_its_sender(
        (mut laptop, mut home) in two_stations(),
        packets in prop::collection::vec(any_packet(), 1..8),
        now in any_start(),
    ) {
        pair(&mut laptop, &mut home)?;
        link(&mut laptop, &mut home, now)?;
        let from_laptop = inner_address_of(&laptop.key());

        for packet in packets {
            let letter = laptop.send_last(&home, &packet, now)?;

            prop_assert_eq!(letter.route.remote, home.place);
            prop_assert_ne!(&letter.datagram, &packet);
            prop_assert_eq!(
                home.hear(&letter.datagram, laptop.place, now)?,
                Arrival::Packet {
                    from: from_laptop,
                    contents: packet,
                    question: None,
                },
            );
        }
    }

    #[test]
    fn test_send_packet_property_without_a_checked_way_nothing_leaves(
        (mut laptop, mut home) in two_stations(),
        packet in any_packet(),
        now in any_start(),
        unknown_key in any::<[u8; 32]>(),
    ) {
        pair(&mut laptop, &mut home)?;
        laptop.greet(&home, now)?;
        let to_home = inner_address_of(&home.key());
        let to_unknown = inner_address_of(&unknown_key);

        let before_answer =
            laptop.doorkeeper.send_packet(to_home, &packet, now)?;
        let to_nobody =
            laptop.doorkeeper.send_packet(to_unknown, &packet, now)?;

        prop_assert_eq!(before_answer, vec![]);
        prop_assert_eq!(to_nobody, vec![]);
    }

    #[test]
    fn test_send_packet_property_replies_leave_from_the_written_address(
        (mut laptop, mut home) in two_stations(),
        packet in any_packet(),
        now in any_start(),
    ) {
        pair(&mut laptop, &mut home)?;
        link(&mut laptop, &mut home, now)?;
        let to_laptop = inner_address_of(&laptop.key());

        let letters =
            home.doorkeeper.send_packet(to_laptop, &packet, now)?;

        prop_assert_eq!(letters.len(), 1);
        prop_assert_eq!(letters[0].route.local, Some(home.place));
    }

    #[test]
    fn test_receive_property_a_packet_far_older_than_the_newest_is_dropped(
        (mut laptop, mut home) in two_stations(),
        old_packet in any_packet(),
        new_packet in any_packet(),
        now in any_start(),
        gap in MILLISECOND..2 * LARGEST_DRIFT,
    ) {
        pair(&mut laptop, &mut home)?;
        link(&mut laptop, &mut home, now)?;
        let start = now + MILLISECOND;
        let old_letter = laptop.send_last(&home, &old_packet, start)?;
        let later = start + gap;
        link(&mut laptop, &mut home, later)?;
        let new_letter = laptop.send_last(&home, &new_packet, later)?;

        let of_new = home.hear(&new_letter.datagram, laptop.place, later)?;
        let of_old = home.hear(&old_letter.datagram, laptop.place, later)?;

        let is_new_passed_on = matches!(of_new, Arrival::Packet { .. });
        let is_old_passed_on = matches!(of_old, Arrival::Packet { .. });
        prop_assert!(is_new_passed_on);
        prop_assert_eq!(is_old_passed_on, gap <= LARGEST_DRIFT);
    }

    #[test]
    fn test_send_packet_property_no_two_letters_carry_the_same_time(
        (mut laptop, mut home) in two_stations(),
        packet in any_packet(),
        letter_count in 2_usize..10,
        now in any_start(),
    ) {
        pair(&mut laptop, &mut home)?;
        link(&mut laptop, &mut home, now)?;
        let mut newest_time = None;

        for _ in 0..letter_count {
            let letter = laptop.send_last(&home, &packet, now)?;
            let sent_at = read_send_time(&letter.datagram);
            prop_assert!(sent_at > newest_time);
            newest_time = sent_at;
        }
    }

    #[test]
    fn test_send_packet_property_a_small_step_back_loses_no_packet(
        (mut laptop, mut home) in two_stations(),
        packet in any_packet(),
        now in any_start(),
        jump_back in 0..LARGEST_DRIFT,
    ) {
        pair(&mut laptop, &mut home)?;
        link(&mut laptop, &mut home, now)?;

        let letter = laptop.send_last(&home, &packet, now - jump_back)?;
        let arrival = home.hear(&letter.datagram, laptop.place, now)?;

        let is_passed_on = matches!(arrival, Arrival::Packet { .. });
        prop_assert!(is_passed_on);
    }

    #[test]
    fn test_receive_property_nothing_longer_than_a_packet_is_opened(
        (mut laptop, mut home) in two_stations(),
        length in 1_u16..2 * LONGEST_PACKET,
        now in any_start(),
    ) {
        pair(&mut laptop, &mut home)?;
        link(&mut laptop, &mut home, now)?;
        let packet = vec![0x40; usize::from(length)];

        let letter = laptop.send_last(&home, &packet, now)?;
        let arrival = home.hear(&letter.datagram, laptop.place, now)?;

        let is_passed_on = matches!(arrival, Arrival::Packet { .. });
        prop_assert_eq!(is_passed_on, length <= LONGEST_PACKET);
    }

    #[test]
    fn test_receive_property_a_letter_of_an_unknown_kind_changes_nothing(
        secrets in any_two_secrets(),
        places in [any_place(), any_place()],
        kind in any_unknown_kind(),
        words in prop::collection::vec(any::<u8>(), 0..1400),
        packet in any_packet(),
        now in any_start(),
    ) {
        let [mut laptop, mut home] =
            open_stations(&secrets, places, SendTime::MIN)?;
        link(&mut laptop, &mut home, now)?;
        let laptop_keys = EndpointKeys::from_secret(&secrets[0]);
        let door_keys = laptop_keys.derive_door_keys(&home.address)?;
        let contents = [&[kind], words.as_slice()].concat();
        let unknown = seal_datagram(&door_keys.sending, now, &contents)?;

        let of_unknown = home.hear(&unknown, laptop.place, now)?;
        let letter = laptop.send_last(&home, &packet, now)?;
        let of_packet = home.hear(&letter.datagram, laptop.place, now)?;

        prop_assert_eq!(of_unknown, Arrival::Ignored);
        let is_passed_on = matches!(of_packet, Arrival::Packet { .. });
        prop_assert!(is_passed_on);
    }
}
