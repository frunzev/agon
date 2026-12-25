use orchestration_security::machine_fingerprints::{
    fingerprint_machine, is_machine_fingerprint,
};
use proptest::prelude::*;

const FINGERPRINT_LENGTH: usize = 64;

proptest! {
    #[test]
    fn test_fingerprint_machine_property_is_a_stable_valid_fingerprint(
        machine_id in any::<String>(),
    ) {
        let fingerprint = fingerprint_machine(&machine_id);

        prop_assert!(is_machine_fingerprint(&fingerprint));
        prop_assert_eq!(fingerprint_machine(&machine_id), fingerprint);
    }

    #[test]
    fn test_fingerprint_machine_property_other_machines_differ(
        machine_id in any::<String>(),
        other_machine_id in any::<String>(),
    ) {
        prop_assume!(machine_id != other_machine_id);

        let fingerprint = fingerprint_machine(&machine_id);

        prop_assert_ne!(fingerprint, fingerprint_machine(&other_machine_id));
    }

    #[test]
    fn test_fingerprint_machine_property_never_shows_the_machine_id(
        machine_id in "[0-9A-F]{8}-[0-9A-F]{4}-[0-9A-F]{12}",
    ) {
        let fingerprint = fingerprint_machine(&machine_id);

        for part in machine_id.to_lowercase().split('-') {
            let is_long_part = part.len() >= 8;
            prop_assert!(!is_long_part || !fingerprint.contains(part));
        }
    }

    #[test]
    fn test_is_machine_fingerprint_property_other_lengths_are_refused(
        text in "[0-9a-f]{0,130}",
    ) {
        let is_valid = is_machine_fingerprint(&text);

        prop_assert_eq!(is_valid, text.len() == FINGERPRINT_LENGTH);
    }

    #[test]
    fn test_is_machine_fingerprint_property_one_other_letter_is_refused(
        fingerprint in "[0-9a-f]{64}",
        position in 0..FINGERPRINT_LENGTH,
        letter in "[g-zG-Z :/@-]",
    ) {
        let mut changed = fingerprint;
        changed.replace_range(position..=position, &letter);

        prop_assert!(!is_machine_fingerprint(&changed));
    }
}
