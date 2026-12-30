use chrono::{DateTime, TimeDelta, Timelike};
use orchestration_requirements::requirement_files::load_requirement_feature;
use proptest::prelude::*;

use crate::repeat_as_job::device::requirements::jobs_steps::list_job_steps;
use crate::repeat_as_job::device::requirements::scheduled_moments::RepeatedTime;
use crate::support::error_description::describe;
use crate::support::requirements::bound_features::JOBS_FEATURE;
use crate::support::requirements::scenario_variation::{
    ONE_TITLE, distinct_values, run_varied_steps, vary_named_scenario,
};

const PROPERTY_CASES: u32 = 1;

fn run_varied_scenario(
    scenario_name: &str,
    literals: &[&str],
    replacements: &[String],
) -> Result<(), String> {
    let feature = load_requirement_feature(JOBS_FEATURE).map_err(describe)?;
    let varied =
        vary_named_scenario(feature, scenario_name, literals, replacements)?;
    run_varied_steps(&varied, &list_job_steps())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(PROPERTY_CASES))]
    #[test]
    fn test_create_hourly_job_property_starts_at_its_minute(
        replacements in distinct_values(ONE_TITLE),
    ) {
        let outcome = run_varied_scenario(
            "A job starts its run at each scheduled time \
             (every hour at minute 15, 10:15 today)",
            &["Nightly check"],
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_create_daily_job_property_starts_at_its_time(
        replacements in distinct_values(ONE_TITLE),
    ) {
        let outcome = run_varied_scenario(
            "A job starts its run at each scheduled time \
             (every day at 02:00, 02:00 tomorrow)",
            &["Nightly check"],
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_create_weekly_job_property_starts_on_its_day(
        replacements in distinct_values(ONE_TITLE),
    ) {
        let outcome = run_varied_scenario(
            "A job starts its run at each scheduled time \
             (every Monday at 09:00, 09:00 on the next Monday)",
            &["Nightly check"],
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_keep_job_running_property_skips_the_next_time(
        replacements in distinct_values(ONE_TITLE),
    ) {
        let outcome = run_varied_scenario(
            "A job still running skips its next time",
            &["Nightly check"],
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_change_schedule_through_agon_property_moves_the_next_run(
        replacements in distinct_values(ONE_TITLE),
    ) {
        let outcome = run_varied_scenario(
            "The user can change a job's schedule through Agon",
            &["Nightly check"],
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_find_next_moment_property_is_the_next_match(
        seconds in 0_i64..4_000_000_000,
        minute in 0_u32..60,
    ) {
        let after = DateTime::from_timestamp(seconds, 0).unwrap_or_default();
        let repeated_time = RepeatedTime::Hourly { minute };
        let next_moment = repeated_time.find_next_moment(after);
        let is_next = next_moment.is_ok_and(|moment| {
            moment > after
                && moment - after <= TimeDelta::hours(1)
                && moment.minute() == minute
        });
        prop_assert!(is_next);
    }
}
