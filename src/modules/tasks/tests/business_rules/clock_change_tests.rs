use agon_modules::tasks::{
    ClockChange, Schedule, ScheduleProblem, TimeOfDay, next_run_after,
};
use chrono::{DateTime, Datelike, TimeDelta, Timelike, Utc, Weekday};
use proptest::collection::vec;
use proptest::prelude::*;

use crate::support::business_rules::entity_strategies::{
    any_supported_timestamp, ordinary_timestamp, valid_time_of_day, weekday,
};

const MINUTES_PER_DAY: i64 = 24 * 60;
const MOST_CLOCK_CHANGES: usize = 100;

#[derive(Clone, Debug)]
struct ClockedJob {
    on: Option<Weekday>,
    at: TimeOfDay,
    clock_changes: Vec<ClockChange>,
    after: DateTime<Utc>,
}

impl ClockedJob {
    fn schedule(&self) -> Schedule {
        let schedule = self.on.map_or_else(
            || Schedule::every_day(self.at),
            |on| Schedule::every_week(on, self.at),
        );
        schedule.with_clock_changes(self.clock_changes.clone())
    }

    fn read_clock_at(&self, moment: DateTime<Utc>) -> DateTime<Utc> {
        let shift = self
            .clock_changes
            .iter()
            .rfind(|change| change.at <= moment)
            .map_or(0, |change| change.shift_minutes);
        moment + TimeDelta::minutes(i64::from(shift))
    }

    fn is_wanted(&self, clock_time: DateTime<Utc>) -> bool {
        let is_wanted_day =
            self.on.is_none_or(|on| clock_time.weekday() == on);
        is_wanted_day
            && clock_time.hour() == self.at.hour
            && clock_time.minute() == self.at.minute
    }

    fn jumps_over_wanted_time(&self, moment: DateTime<Utc>) -> bool {
        let reached = self.read_clock_at(moment);
        let mut passed = self.read_clock_at(moment - TimeDelta::minutes(1))
            + TimeDelta::minutes(1);
        while passed < reached {
            if self.is_wanted(passed) {
                return true;
            }
            passed += TimeDelta::minutes(1);
        }
        false
    }

    fn was_shown_before(&self, moment: DateTime<Utc>) -> bool {
        let clock_time = self.read_clock_at(moment);
        self.clock_changes.iter().any(|change| {
            change.at <= moment
                && self.read_clock_at(change.at - TimeDelta::minutes(1))
                    >= clock_time
        })
    }

    fn find_model_run(&self, last_look: DateTime<Utc>) -> DateTime<Utc> {
        let start = self.after.timestamp().div_euclid(60) * 60;
        let mut moment =
            DateTime::from_timestamp(start, 0).unwrap_or_default();
        while moment <= last_look {
            moment += TimeDelta::minutes(1);
            let is_wanted = self.is_wanted(self.read_clock_at(moment))
                && !self.was_shown_before(moment);
            if is_wanted || self.jumps_over_wanted_time(moment) {
                return moment;
            }
        }
        last_look
    }
}

fn clocked_job() -> impl Strategy<Value = ClockedJob> {
    (
        proptest::option::of(weekday()),
        valid_time_of_day(),
        ordinary_timestamp(),
        vec((2..40_i64, 0..MINUTES_PER_DAY, -4..=4_i32), 0..4),
        -30..5_i64,
    )
        .prop_map(|(on, at, after, steps, days_to_first)| {
            let day_start = after.timestamp().div_euclid(86_400) * 86_400;
            let mut at_moment = DateTime::from_timestamp(day_start, 0)
                .unwrap_or_default()
                + TimeDelta::days(days_to_first);
            let mut clock_changes = Vec::new();
            for (days, minutes, half_hours) in steps {
                at_moment +=
                    TimeDelta::days(days) + TimeDelta::minutes(minutes);
                clock_changes.push(ClockChange {
                    at: at_moment,
                    shift_minutes: half_hours * 30,
                });
            }
            ClockedJob {
                on,
                at,
                clock_changes,
                after,
            }
        })
}

fn any_clock_change() -> impl Strategy<Value = ClockChange> {
    (any_supported_timestamp(), any::<i32>())
        .prop_map(|(at, shift_minutes)| ClockChange { at, shift_minutes })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    #[test]
    fn test_next_run_after_property_follows_the_clock_on_the_wall(
        job in clocked_job(),
    ) {
        let next_run = next_run_after(&job.schedule(), job.after);

        let last_look = job.after + TimeDelta::days(9);
        let expected = job.find_model_run(last_look);
        prop_assert!(expected < last_look);
        prop_assert_eq!(next_run, Ok(expected));
    }

    #[test]
    fn test_next_run_after_property_unchanged_clocks_change_nothing(
        job in clocked_job(),
    ) {
        let still_clock = ClockedJob {
            clock_changes: job
                .clock_changes
                .iter()
                .map(|change| ClockChange { shift_minutes: 0, ..*change })
                .collect(),
            ..job.clone()
        };
        let without = ClockedJob { clock_changes: Vec::new(), ..job };

        prop_assert_eq!(
            next_run_after(&still_clock.schedule(), still_clock.after),
            next_run_after(&without.schedule(), without.after)
        );
    }

    #[test]
    fn test_next_run_after_property_refuses_clocks_out_of_order(
        job in clocked_job(),
        change in any_clock_change(),
    ) {
        let doubled = ClockedJob {
            clock_changes: vec![change, change],
            ..job
        };

        prop_assert_eq!(
            next_run_after(&doubled.schedule(), doubled.after),
            Err(ScheduleProblem::InvalidClockChanges)
        );
    }

    #[test]
    fn test_next_run_after_property_refuses_too_many_clock_changes(
        job in clocked_job(),
        surplus in 1..20_i64,
    ) {
        let count = i64::try_from(MOST_CLOCK_CHANGES)? + surplus;
        let crowded = ClockedJob {
            clock_changes: (0..count)
                .map(|days| ClockChange {
                    at: job.after + TimeDelta::days(days),
                    shift_minutes: 0,
                })
                .collect(),
            ..job
        };

        prop_assert_eq!(
            next_run_after(&crowded.schedule(), crowded.after),
            Err(ScheduleProblem::InvalidClockChanges)
        );
    }

    #[test]
    fn test_next_run_after_fuzz_any_clock_changes_give_run_or_problem(
        at in valid_time_of_day(),
        mut clock_changes in vec(any_clock_change(), 0..5),
        small_shifts in any::<bool>(),
        after in any_supported_timestamp(),
    ) {
        if small_shifts {
            clock_changes.sort_by_key(|change| change.at);
            for change in &mut clock_changes {
                change.shift_minutes %= 24 * 60;
            }
        }
        let schedule =
            Schedule::every_day(at).with_clock_changes(clock_changes);

        if let Ok(next_run) = next_run_after(&schedule, after) {
            prop_assert!(next_run > after);
        }
    }
}
