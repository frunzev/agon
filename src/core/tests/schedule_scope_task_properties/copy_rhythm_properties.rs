use std::time::Duration;

use orchestration_core::copy_rhythm::{LONGEST_COPY_PAUSE, pause_after_copy};
use proptest::prelude::*;

const LONGEST_TIME_MILLISECONDS: u64 = 60 * 60 * 1000;

fn any_time() -> impl Strategy<Value = Duration> {
    (0..LONGEST_TIME_MILLISECONDS).prop_map(Duration::from_millis)
}

proptest! {
    #[test]
    fn test_pause_after_copy_property_a_wait_for_news_is_no_slow_line(
        longest_wait in any_time(),
        share in 0.0..=1.0_f64,
    ) {
        let copying = longest_wait.mul_f64(share).min(longest_wait);

        let pause = pause_after_copy(copying, longest_wait);

        prop_assert_eq!(pause, Duration::ZERO);
    }

    #[test]
    fn test_pause_after_copy_property_a_slow_line_is_free_most_of_the_time(
        longest_wait in any_time(),
        sending in any_time(),
    ) {
        let pause = pause_after_copy(longest_wait + sending, longest_wait);

        let is_longer_than_sending = pause > sending;
        prop_assert!(pause <= LONGEST_COPY_PAUSE);
        prop_assert!(
            sending.is_zero()
                || is_longer_than_sending
                || pause == LONGEST_COPY_PAUSE
        );
    }
}
