use std::time::{Duration, Instant};

use agon_modules::devices::{VISITOR_FAREWELL, VisitorStay};
use proptest::collection::vec;
use proptest::prelude::*;

const MOST_LOOKS: usize = 12;
const LONGEST_PAUSE_MILLISECONDS: u64 = 60_000;

#[derive(Clone, Copy, Debug)]
struct Look {
    pause: Duration,
    is_invited: bool,
}

prop_compose! {
    fn any_look()(
        pause_milliseconds in 0..=LONGEST_PAUSE_MILLISECONDS,
        is_invited in any::<bool>(),
    ) -> Look {
        Look {
            pause: Duration::from_millis(pause_milliseconds),
            is_invited,
        }
    }
}

fn look_along(looks: &[Look]) -> (VisitorStay, Instant) {
    let mut stay = VisitorStay::default();
    let mut now = Instant::now();
    for look in looks {
        now += look.pause;
        let _is_over = stay.is_over(look.is_invited, now);
    }
    (stay, now)
}

proptest! {
    #[test]
    fn test_is_over_property_a_slow_look_never_shortens_the_farewell(
        looks in vec(any_look(), 0..MOST_LOOKS),
        slow_look in any_look(),
        later_share in 0.0..1.0,
    ) {
        let (mut stay, invited_at) = look_along(&looks);
        prop_assert!(!stay.is_over(true, invited_at));

        let code_used_at = invited_at + slow_look.pause;
        let later = VISITOR_FAREWELL.mul_f64(later_share);

        prop_assert!(!stay.is_over(false, code_used_at));
        prop_assert!(!stay.is_over(false, code_used_at + later));
    }

    #[test]
    fn test_is_over_property_the_farewell_ends(
        looks in vec(any_look(), 0..MOST_LOOKS),
        later in any_look(),
    ) {
        let (mut stay, now) = look_along(&looks);
        let _is_over = stay.is_over(false, now);

        let farewell_ends = now + VISITOR_FAREWELL;

        prop_assert!(stay.is_over(false, farewell_ends + later.pause));
    }

    #[test]
    fn test_is_over_property_an_invited_visitor_stays(
        looks in vec(any_look(), 0..MOST_LOOKS),
        later in any_look(),
    ) {
        let (mut stay, now) = look_along(&looks);

        prop_assert!(!stay.is_over(true, now + later.pause));
    }
}
