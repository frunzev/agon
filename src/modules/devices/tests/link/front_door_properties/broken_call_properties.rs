use agon_modules::devices::EndpointSecret;
use proptest::prelude::*;

use crate::link::any_secret::any_secret;
use crate::link::front_door_properties::broken_calls::{
    LONGEST_REFUSAL, any_broken_calls,
};
use crate::link::front_door_properties::privacy_steps::require_absent;
use crate::link::front_door_properties::relay_talks::send_broken_calls;
use crate::link::front_door_properties::town::build_runtime;

const BROKEN_CALL_CASES: u32 = 8;

fn any_three_secrets() -> impl Strategy<Value = [EndpointSecret; 3]> {
    [any_secret(), any_secret(), any_secret()]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(BROKEN_CALL_CASES))]

    #[test]
    fn test_courier_property_a_broken_call_learns_nothing(
        secrets in any_three_secrets(),
        calls in any_broken_calls(),
    ) {
        let talking = send_broken_calls(secrets, &calls);
        let talk = build_runtime()?.block_on(talking)?;

        prop_assert!(talk.refusals.len() <= calls.len());
        for refusal in &talk.refusals {
            prop_assert!(refusal.len() <= LONGEST_REFUSAL);
            for key in &talk.hidden_keys {
                prop_assert_eq!(require_absent(refusal, key), Ok(()));
            }
        }
        prop_assert_eq!(talk.words_told, [[true, true], [true, true]]);
    }
}
