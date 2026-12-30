use chrono::{
    DateTime, Datelike, NaiveTime, TimeDelta, Timelike, Utc, Weekday,
};

use crate::support::error_description::describe;

const CLOCK_TIME_FORMAT: &str = "%H:%M";
const SEARCHED_MINUTES: i64 = 8 * 24 * 60;

#[derive(Clone, Copy, Debug)]
pub enum RepeatedTime {
    Hourly { minute: u32 },
    Daily { time: NaiveTime },
    OnMondays { time: NaiveTime },
}

pub fn read_clock_time(text: &str) -> Result<NaiveTime, String> {
    NaiveTime::parse_from_str(text, CLOCK_TIME_FORMAT).map_err(describe)
}

fn is_at_time(moment: DateTime<Utc>, time: NaiveTime) -> bool {
    moment.hour() == time.hour() && moment.minute() == time.minute()
}

impl RepeatedTime {
    fn includes(self, moment: DateTime<Utc>) -> bool {
        match self {
            Self::Hourly { minute } => moment.minute() == minute,
            Self::Daily { time } => is_at_time(moment, time),
            Self::OnMondays { time } => {
                moment.weekday() == Weekday::Mon && is_at_time(moment, time)
            }
        }
    }

    pub fn find_next_moment(
        self,
        after: DateTime<Utc>,
    ) -> Result<DateTime<Utc>, String> {
        let passed_seconds = i64::from(after.second());
        let passed_nanoseconds = i64::from(after.nanosecond());
        let started_minute = after
            - TimeDelta::seconds(passed_seconds)
            - TimeDelta::nanoseconds(passed_nanoseconds);
        for minutes_ahead in 1..=SEARCHED_MINUTES {
            let moment = started_minute + TimeDelta::minutes(minutes_ahead);
            if self.includes(moment) {
                return Ok(moment);
            }
        }
        Err(format!("{self:?} never comes"))
    }
}
