use crate::doorkeeper::ways::WAY_LIMIT;
use crate::sealed_datagram::{SECOND, SendTime};

const LONGEST_LAG: SendTime = SECOND;
const LONGEST_SILENCE: SendTime = 6 * SECOND;

pub(super) type ArrivingWays = [bool; WAY_LIMIT];

#[derive(Debug, Default)]
pub(super) struct WayArrivals {
    heard_at_by_way: [Option<SendTime>; WAY_LIMIT],
    last_heard_at: SendTime,
}

impl WayArrivals {
    pub(super) fn note(&mut self, way_number: u8, now: SendTime) {
        self.heard_at_by_way[usize::from(way_number)] = Some(now);
        self.last_heard_at = now;
    }

    pub(super) fn list(&self, now: SendTime) -> ArrivingWays {
        let is_silent = now.abs_diff(self.last_heard_at) > LONGEST_SILENCE;
        self.heard_at_by_way.map(|heard_at| {
            let lag = heard_at.map(|time| self.last_heard_at.abs_diff(time));
            !is_silent && lag.is_some_and(|lag| lag <= LONGEST_LAG)
        })
    }
}
