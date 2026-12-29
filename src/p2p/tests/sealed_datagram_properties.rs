use orchestration_p2p::endpoint_keys::DoorKey;
use orchestration_p2p::sealed_datagram::{
    SEAL_LENGTH, open_datagram, read_send_time, seal_datagram,
};
use proptest::prelude::*;

const LONGEST_CONTENTS: usize = 1500;
const LONGEST_JUNK: usize = 2000;
const RECOGNISABLE_LENGTH: usize = 8;

fn any_key() -> impl Strategy<Value = DoorKey> {
    any::<[u8; 32]>().prop_map(DoorKey::new)
}

fn any_contents() -> impl Strategy<Value = Vec<u8>> {
    prop::collection::vec(any::<u8>(), 0..LONGEST_CONTENTS)
}

fn holds(whole: &[u8], part: &[u8]) -> bool {
    whole.windows(part.len()).any(|window| window == part)
}

proptest! {
    #[test]
    fn test_seal_datagram_property_the_right_key_opens_it_unchanged(
        key in any_key(),
        sent_at in any::<u64>(),
        contents in any_contents(),
    ) {
        let datagram = seal_datagram(&key, sent_at, &contents)?;

        prop_assert_eq!(datagram.len(), contents.len() + SEAL_LENGTH);
        prop_assert_eq!(read_send_time(&datagram), Some(sent_at));
        prop_assert_eq!(open_datagram(&key, &datagram), Some(contents));
    }

    #[test]
    fn test_open_datagram_property_any_changed_bit_is_refused(
        key in any_key(),
        sent_at in any::<u64>(),
        contents in any_contents(),
        position in any::<prop::sample::Index>(),
        changed_bit in 0..8,
    ) {
        let mut datagram = seal_datagram(&key, sent_at, &contents)?;
        let changed_byte = position.index(datagram.len());
        datagram[changed_byte] ^= 1_u8 << changed_bit;

        prop_assert_eq!(open_datagram(&key, &datagram), None);
    }

    #[test]
    fn test_open_datagram_property_another_key_is_refused(
        key in any_key(),
        other_key in any_key(),
        sent_at in any::<u64>(),
        contents in any_contents(),
    ) {
        prop_assume!(key != other_key);

        let datagram = seal_datagram(&key, sent_at, &contents)?;

        prop_assert_eq!(open_datagram(&other_key, &datagram), None);
    }

    #[test]
    fn test_open_datagram_property_a_cut_or_longer_datagram_is_refused(
        key in any_key(),
        sent_at in any::<u64>(),
        contents in any_contents(),
        cut_at in any::<prop::sample::Index>(),
        added in prop::collection::vec(any::<u8>(), 1..64),
    ) {
        let datagram = seal_datagram(&key, sent_at, &contents)?;
        let cut = &datagram[..cut_at.index(datagram.len())];
        let longer = [datagram.as_slice(), added.as_slice()].concat();

        prop_assert_eq!(open_datagram(&key, cut), None);
        prop_assert_eq!(open_datagram(&key, &longer), None);
    }

    #[test]
    fn test_seal_datagram_property_the_same_words_never_look_the_same(
        key in any_key(),
        sent_at in any::<u64>(),
        contents in prop::collection::vec(
            any::<u8>(),
            RECOGNISABLE_LENGTH..LONGEST_CONTENTS,
        ),
    ) {
        let first = seal_datagram(&key, sent_at, &contents)?;
        let second = seal_datagram(&key, sent_at, &contents)?;

        prop_assert_ne!(&first[8..], &second[8..]);
        prop_assert!(!holds(&first, &contents));
        prop_assert!(!holds(&first, key.as_slice()));
    }

    #[test]
    fn test_open_datagram_property_junk_is_refused_without_panic(
        key in any_key(),
        junk in prop::collection::vec(any::<u8>(), 0..LONGEST_JUNK),
    ) {
        prop_assert_eq!(open_datagram(&key, &junk), None);
        prop_assert_eq!(read_send_time(&junk).is_some(), junk.len() >= 8);
    }
}
