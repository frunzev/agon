use agon_modules::tasks::{Schedule, TimeOfDay};
use proptest::prelude::*;

const MINUTES_PER_HOUR: u32 = 60;
const HOURS_PER_DAY: u32 = 24;

pub fn schedule_strategy() -> impl Strategy<Value = Schedule> {
    prop_oneof![
        (0..MINUTES_PER_HOUR).prop_map(|minute| Schedule::Hour { minute }),
        (0..HOURS_PER_DAY, 0..MINUTES_PER_HOUR).prop_map(|(hour, minute)| {
            Schedule::Day {
                at: TimeOfDay { hour, minute },
            }
        }),
    ]
}
