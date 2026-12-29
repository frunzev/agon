use std::sync::{Mutex, PoisonError};

use chrono::{DateTime, TimeDelta, Utc};
use orchestration_server::Clock;

#[derive(Debug, Default)]
pub struct ShiftedClock {
    shift: Mutex<TimeDelta>,
}

impl ShiftedClock {
    pub fn move_forward(&self, distance: TimeDelta) {
        let mut shift =
            self.shift.lock().unwrap_or_else(PoisonError::into_inner);
        *shift += distance;
    }
}

impl Clock for ShiftedClock {
    fn now(&self) -> DateTime<Utc> {
        let shift = self.shift.lock().unwrap_or_else(PoisonError::into_inner);
        Utc::now() + *shift
    }
}
