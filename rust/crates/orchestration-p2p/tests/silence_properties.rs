use std::time::Duration;

use orchestration_p2p::silence::{Exchange, Silence};
use proptest::collection::vec;
use proptest::prelude::*;
use tokio::time::Instant;

const LONGEST_PAUSE_MILLISECONDS: u64 = 5_000;

#[derive(Clone, Copy, Debug)]
struct Step {
    pause: Duration,
    is_asked: bool,
    is_heard: bool,
}

fn any_step() -> impl Strategy<Value = Step> {
    (
        0..LONGEST_PAUSE_MILLISECONDS,
        any::<bool>(),
        prop::bool::weighted(0.2),
    )
        .prop_map(|(milliseconds, is_asked, is_heard)| Step {
            pause: Duration::from_millis(milliseconds),
            is_asked,
            is_heard,
        })
}

proptest! {
    #[test]
    fn test_measure_property_silence_runs_from_the_first_unanswered_question(
        steps in vec(any_step(), 1..40),
    ) {
        let mut silence = Silence::default();
        let mut exchange = Exchange::default();
        let mut now = Instant::now();
        let mut first_unanswered = None;
        for step in steps {
            now += step.pause;
            exchange.asked_count += u64::from(step.is_asked);
            exchange.heard_count += u64::from(step.is_heard);
            if step.is_heard {
                first_unanswered = None;
            } else if step.is_asked {
                first_unanswered.get_or_insert(now);
            }

            let measured = silence.measure(exchange, now);

            let expected = first_unanswered
                .map_or(Duration::ZERO, |asked_at| now - asked_at);
            prop_assert_eq!(measured, expected);
        }
    }
}
