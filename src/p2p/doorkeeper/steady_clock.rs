use crate::sealed_datagram::{SECOND, SendTime};

const LARGEST_IGNORED_STEP: SendTime = SECOND;

#[derive(Clone, Copy, Debug)]
pub(super) struct Moment {
    pub(super) clock_time: SendTime,
    pub(super) steady_time: SendTime,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct SteadyClock {
    last_clock_time: SendTime,
    set_back_by: SendTime,
}

impl SteadyClock {
    pub(super) fn new(clock_time: SendTime) -> Self {
        Self {
            last_clock_time: clock_time,
            set_back_by: 0,
        }
    }

    pub(super) fn read(&mut self, clock_time: SendTime) -> Moment {
        if clock_time + LARGEST_IGNORED_STEP < self.last_clock_time {
            self.set_back_by += self.last_clock_time - clock_time;
        }
        self.last_clock_time = clock_time;
        Moment {
            clock_time,
            steady_time: clock_time + self.set_back_by,
        }
    }
}
