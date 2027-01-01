use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use agon_modules::agents::MachineRemovals;
use proptest::collection::vec;
use proptest::prelude::*;
use tokio::runtime::Runtime;
use tokio::task::JoinSet;
use tokio::time::sleep;

use crate::support::property_failure::fail;

const REMOVAL_CASES: u32 = 20;
const LONGEST_REMOVAL_MILLIS: u64 = 30;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(REMOVAL_CASES))]

    #[test]
    fn test_machine_removals_property_every_waiter_waits_for_all_of_them(
        removal_millis in vec(0..LONGEST_REMOVAL_MILLIS, 0..6),
        waiter_count in 1_usize..6,
    ) {
        let removals = MachineRemovals::default();
        let ended = Arc::new(AtomicUsize::new(0));
        let removal_count = removal_millis.len();
        let runtime = Runtime::new().map_err(fail)?;

        let seen_endings = runtime.block_on(async {
            for millis in removal_millis {
                let ended = Arc::clone(&ended);
                removals.begin(async move {
                    sleep(Duration::from_millis(millis)).await;
                    ended.fetch_add(1, Ordering::SeqCst);
                });
            }
            let mut waiters = JoinSet::new();
            for _waiter in 0..waiter_count {
                let removals = removals.clone();
                let ended = Arc::clone(&ended);
                waiters.spawn(async move {
                    removals.wait_until_done().await;
                    ended.load(Ordering::SeqCst)
                });
            }
            waiters.join_all().await
        });

        prop_assert_eq!(seen_endings, vec![removal_count; waiter_count]);
    }

    #[test]
    fn test_machine_removals_property_a_stopped_waiter_disturbs_no_other(
        millis in 5..LONGEST_REMOVAL_MILLIS,
    ) {
        let removals = MachineRemovals::default();
        let ended = Arc::new(AtomicUsize::new(0));
        let runtime = Runtime::new().map_err(fail)?;

        let seen_ending = runtime.block_on(async {
            let noting = Arc::clone(&ended);
            removals.begin(async move {
                sleep(Duration::from_millis(millis)).await;
                noting.fetch_add(1, Ordering::SeqCst);
            });
            tokio::select! {
                biased;
                () = removals.wait_until_done() => {}
                () = sleep(Duration::ZERO) => {}
            }
            removals.wait_until_done().await;
            ended.load(Ordering::SeqCst)
        });

        prop_assert_eq!(seen_ending, 1);
    }
}
