use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::Duration;

use proptest::prelude::*;

use crate::support::requirements::starting_turns::{
    MOST_STARTS_AT_ONCE, StartingTurn,
};

const TURN_CASES: u32 = 2;
const MOST_ASKING_STARTS: usize = 30;
const START_LENGTH: Duration = Duration::from_millis(2);

fn count_most_starts_at_once(asking_starts: usize) -> usize {
    let running_starts = AtomicUsize::new(0);
    let most_starts = AtomicUsize::new(0);
    thread::scope(|scope| {
        for _ in 0..asking_starts {
            scope.spawn(|| {
                let _turn = StartingTurn::wait_for_one();
                let earlier_starts =
                    running_starts.fetch_add(1, Ordering::SeqCst);
                most_starts.fetch_max(earlier_starts + 1, Ordering::SeqCst);
                thread::sleep(START_LENGTH);
                running_starts.fetch_sub(1, Ordering::SeqCst);
            });
        }
    });
    most_starts.into_inner()
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(TURN_CASES))]

    #[test]
    fn test_wait_for_one_property_never_more_starts_than_turns(
        asking_starts in 1..=MOST_ASKING_STARTS,
    ) {
        let most_starts = count_most_starts_at_once(asking_starts);

        prop_assert!(most_starts >= 1);
        prop_assert!(most_starts <= MOST_STARTS_AT_ONCE);
    }
}
