use orchestration_hub::keep_awake::{KeepAwakeError, KeepAwakeGuard};
use proptest::prelude::*;

use crate::process_and_cover_properties::target_folders::fail_with;

const KEEP_AWAKE_CASES: u32 = 4;
const LARGEST_GUARD_COUNT: usize = 4;
const KEEP_AWAKE_REASON: &str = "Agent runs are in progress";
const GUARD_DESCRIPTION: &str = "KeepAwakeGuard { .. }";
const ERROR_SENTENCE: &str = "could not keep the computer awake: ";

fn acquire_guards(count: usize) -> Result<Vec<KeepAwakeGuard>, TestCaseError> {
    let mut guards = Vec::new();
    for _ in 0..count {
        guards.push(
            KeepAwakeGuard::acquire()
                .map_err(|problem| fail_with(&problem))?,
        );
    }
    Ok(guards)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(KEEP_AWAKE_CASES))]

    #[test]
    fn test_keep_awake_guard_fmt_property_hides_its_insides(
        guard_count in 1..=LARGEST_GUARD_COUNT,
    ) {
        let guards = acquire_guards(guard_count)?;

        for guard in &guards {
            prop_assert_eq!(format!("{guard:?}"), GUARD_DESCRIPTION);
        }
    }

    #[test]
    fn test_keep_awake_guard_fmt_property_never_names_the_reason(
        guard_count in 1..=LARGEST_GUARD_COUNT,
    ) {
        let guards = acquire_guards(guard_count)?;

        for guard in &guards {
            let pretty = format!("{guard:#?}");
            prop_assert!(!pretty.contains(KEEP_AWAKE_REASON));
            prop_assert!(pretty.starts_with("KeepAwakeGuard"));
        }
    }

    #[test]
    fn test_keep_awake_guard_fmt_property_is_the_same_for_every_guard(
        guard_count in 2..=LARGEST_GUARD_COUNT,
    ) {
        let guards = acquire_guards(guard_count)?;

        let first = format!("{:?}", guards[0]);
        for guard in &guards {
            let described = format!("{guard:?}");
            prop_assert_eq!(&described, &first);
        }
    }

    #[test]
    fn test_keep_awake_error_fmt_property_names_the_reason(
        reason in any::<String>(),
    ) {
        let error = KeepAwakeError::Unavailable(reason.clone());

        let expected = format!("{ERROR_SENTENCE}{reason}");
        prop_assert_eq!(error.to_string(), expected);
    }

    #[test]
    fn test_keep_awake_error_fmt_property_distinct_reasons_stay_apart(
        first_reason in any::<String>(),
        second_reason in any::<String>(),
    ) {
        let first = KeepAwakeError::Unavailable(first_reason.clone());
        let second = KeepAwakeError::Unavailable(second_reason.clone());

        let messages_match = first.to_string() == second.to_string();
        prop_assert_eq!(messages_match, first_reason == second_reason);
    }

    #[test]
    fn test_keep_awake_error_fmt_property_debug_names_the_variant(
        reason in "[a-zA-Z0-9 ]{0,30}",
    ) {
        let error = KeepAwakeError::Unavailable(reason.clone());

        let debugged = format!("{error:?}");
        prop_assert!(debugged.starts_with("Unavailable("));
        prop_assert!(debugged.contains(&reason));
    }
}
