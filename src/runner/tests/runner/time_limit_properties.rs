use std::time::Duration;

use orchestration_core::step_limits::{StepLimits, describe_time_limit};
use orchestration_runner::time_limit::{
    TimeLimitReached, finish_in_time, start_time_limit,
};
use proptest::option;
use proptest::prelude::*;
use proptest::test_runner::TestCaseError;
use tokio::runtime::Builder;
use tokio::time::sleep;

const LONGEST_WORK_SECONDS: u32 = 100_000;

fn run_on_a_skipped_clock<Outcome>(
    work: impl Future<Output = Outcome>,
) -> Result<Outcome, TestCaseError> {
    let runtime = Builder::new_current_thread()
        .enable_time()
        .start_paused(true)
        .build()?;
    Ok(runtime.block_on(work))
}

proptest! {
    #[test]
    fn test_finish_in_time_property_only_work_over_the_limit_is_stopped(
        time_limit_seconds in option::of(1..LONGEST_WORK_SECONDS),
        work_seconds in 0..LONGEST_WORK_SECONDS,
    ) {
        prop_assume!(time_limit_seconds != Some(work_seconds));
        let limits = StepLimits {
            time_limit_seconds,
            allowed_hosts: Vec::new(),
        };

        let outcome = run_on_a_skipped_clock(async {
            let time_limit = start_time_limit(&limits);
            finish_in_time(time_limit.as_ref(), async {
                sleep(Duration::from_secs(u64::from(work_seconds))).await;
                Ok::<u32, TimeLimitReached>(work_seconds)
            })
            .await
        })?;

        let expected = match time_limit_seconds {
            Some(limit) if work_seconds > limit => {
                Err(TimeLimitReached(describe_time_limit(limit)))
            }
            _ => Ok(work_seconds),
        };
        prop_assert_eq!(outcome, expected);
    }

    #[test]
    fn test_start_time_limit_property_a_limit_covers_all_the_work_together(
        limit in 2..LONGEST_WORK_SECONDS,
    ) {
        let limits = StepLimits {
            time_limit_seconds: Some(limit),
            allowed_hosts: Vec::new(),
        };
        let part = Duration::from_secs(u64::from(limit / 2 + 1));

        let outcomes = run_on_a_skipped_clock(async {
            let time_limit = start_time_limit(&limits);
            let mut outcomes = Vec::new();
            for _ in 0..2 {
                let work = async {
                    sleep(part).await;
                    Ok::<(), TimeLimitReached>(())
                };
                outcomes.push(finish_in_time(time_limit.as_ref(), work).await);
            }
            outcomes
        })?;

        prop_assert!(outcomes[0].is_ok());
        prop_assert!(outcomes[1].is_err());
    }
}
