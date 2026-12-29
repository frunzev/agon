use std::path::PathBuf;
use std::time::Duration;

use chrono::TimeDelta;

pub const EVENTS_LONG_POLL_TIMEOUT: Duration = Duration::from_secs(25);
pub const ABANDONED_STEP_TIMEOUT: TimeDelta = TimeDelta::minutes(2);
pub const RUNNER_PRESENCE_TIMEOUT: TimeDelta = TimeDelta::seconds(60);
pub const SCHEDULER_INTERVAL: Duration = Duration::from_secs(15);

pub const STANDARD_SERVER_TIMINGS: ServerTimings = ServerTimings {
    scheduler_interval: SCHEDULER_INTERVAL,
    runner_presence_timeout: RUNNER_PRESENCE_TIMEOUT,
    abandoned_step_timeout: ABANDONED_STEP_TIMEOUT,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ServerTimings {
    pub scheduler_interval: Duration,
    pub runner_presence_timeout: TimeDelta,
    pub abandoned_step_timeout: TimeDelta,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServerSettings {
    pub data_directory: PathBuf,
    pub public_address: String,
    pub long_poll_timeout: Duration,
    pub timings: ServerTimings,
}
