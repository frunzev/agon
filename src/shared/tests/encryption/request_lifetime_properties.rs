use agon_shared::encryption::{sign_request, verify_request};
use chrono::TimeDelta;
use proptest::prelude::*;

use super::sample_receiver::SAMPLE_RECEIVER;
use super::secret_strategies::{
    message_strategy, moment_strategy, secret_strategy,
};
use super::signer_support::open_signer;

const METHOD: &str = "POST";
const PATH: &str = "/runs";
const WINDOW_NANOSECONDS: i64 = 300_000_000_000;

proptest! {
    #[test]
    fn test_lifetime_left_property_ends_when_the_request_is_refused(
        secret in secret_strategy(),
        body in message_strategy(),
        timestamp in moment_strategy(),
        delay in 0..=WINDOW_NANOSECONDS,
        later in 0..=2 * WINDOW_NANOSECONDS,
    ) {
        let signer = open_signer(&secret)?;
        let signature = sign_request(
            &signer.identity,
            &SAMPLE_RECEIVER,
            METHOD,
            PATH,
            timestamp,
            &body,
        )?;
        let now = timestamp + TimeDelta::nanoseconds(delay);

        let lifetime = signature.lifetime_left(now);
        let verification = verify_request(
            &signature,
            &signer.signer_key,
            &SAMPLE_RECEIVER,
            METHOD,
            PATH,
            now + TimeDelta::nanoseconds(later),
        );

        let is_over = lifetime.as_nanos() < u128::try_from(later)?;
        prop_assert_eq!(verification.is_err(), is_over);
    }
}
