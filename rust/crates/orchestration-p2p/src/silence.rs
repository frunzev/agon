use std::time::Duration;

use tokio::time::Instant;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Exchange {
    pub asked_count: u64,
    pub heard_count: u64,
}

#[derive(Debug, Default)]
pub struct Silence {
    latest: Exchange,
    unanswered_since: Option<Instant>,
}

impl Silence {
    pub fn measure(&mut self, exchange: Exchange, now: Instant) -> Duration {
        if exchange.heard_count != self.latest.heard_count {
            self.latest = exchange;
            self.unanswered_since = None;
            return Duration::ZERO;
        }
        if exchange.asked_count == self.latest.asked_count {
            return Duration::ZERO;
        }
        now - *self.unanswered_since.get_or_insert(now)
    }
}
