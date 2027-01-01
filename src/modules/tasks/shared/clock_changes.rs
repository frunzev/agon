use chrono::{DateTime, TimeDelta, Utc};

use super::schedule_rules::ScheduleProblem;
use super::task::ClockChange;

const MOST_CLOCK_CHANGES: usize = 100;
const LARGEST_SHIFT_MINUTES: i32 = 24 * 60;

pub(super) fn find_next_moment(
    clock_changes: &[ClockChange],
    after: DateTime<Utc>,
    find_next_clock_time: impl Fn(
        DateTime<Utc>,
    ) -> Result<DateTime<Utc>, ScheduleProblem>,
) -> Result<DateTime<Utc>, ScheduleProblem> {
    if clock_changes.is_empty() {
        return find_next_clock_time(after);
    }
    check_clock_changes(clock_changes)?;

    let earliest_shift = minutes(-LARGEST_SHIFT_MINUTES - 1);
    let mut clock_time = after
        .checked_add_signed(earliest_shift)
        .ok_or(ScheduleProblem::OutOfRange)?;
    loop {
        clock_time = find_next_clock_time(clock_time)?;
        let moment = find_moment_of(clock_time, clock_changes)
            .ok_or(ScheduleProblem::OutOfRange)?;
        if moment > after {
            return Ok(moment);
        }
    }
}

fn check_clock_changes(
    clock_changes: &[ClockChange],
) -> Result<(), ScheduleProblem> {
    let are_in_order =
        clock_changes.is_sorted_by(|earlier, later| earlier.at < later.at);
    let has_usable_shifts = clock_changes.iter().all(|change| {
        (-LARGEST_SHIFT_MINUTES..=LARGEST_SHIFT_MINUTES)
            .contains(&change.shift_minutes)
    });
    let is_usable = clock_changes.len() <= MOST_CLOCK_CHANGES
        && are_in_order
        && has_usable_shifts;
    is_usable
        .then_some(())
        .ok_or(ScheduleProblem::InvalidClockChanges)
}

fn find_moment_of(
    clock_time: DateTime<Utc>,
    clock_changes: &[ClockChange],
) -> Option<DateTime<Utc>> {
    let mut shift = TimeDelta::zero();
    for change in clock_changes {
        let next_shift = minutes(change.shift_minutes);
        if clock_time < change.at.checked_add_signed(shift)? {
            break;
        }
        if clock_time < change.at.checked_add_signed(next_shift)? {
            return Some(change.at);
        }
        shift = next_shift;
    }
    clock_time.checked_sub_signed(shift)
}

fn minutes(count: i32) -> TimeDelta {
    TimeDelta::minutes(i64::from(count))
}
