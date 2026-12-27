use crate::doorkeeper::steady_clock::Moment;
use crate::sealed_datagram::{SECOND, SendTime};

const LARGEST_DRIFT: SendTime = 10 * SECOND;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Belief {
    Checked,
    Doubtful,
    Refused,
}

#[derive(Clone, Copy, Debug)]
struct CheckedTime {
    sent_at: SendTime,
    heard_at: SendTime,
}

impl CheckedTime {
    fn translate(&self, sent_at: SendTime) -> SendTime {
        (self.heard_at + sent_at).saturating_sub(self.sent_at)
    }
}

#[derive(Debug)]
pub(super) struct PeerClock {
    known_since: SendTime,
    doubted_until: SendTime,
    checked_time: Option<CheckedTime>,
}

impl PeerClock {
    pub(super) fn new(known_since: SendTime) -> Self {
        Self {
            known_since,
            doubted_until: 0,
            checked_time: None,
        }
    }

    pub(super) fn note_checked(
        &mut self,
        sent_at: SendTime,
        heard_at: SendTime,
    ) {
        self.known_since = self.known_since.min(heard_at);
        self.checked_time = Some(CheckedTime { sent_at, heard_at });
    }

    pub(super) fn judge(&mut self, sent_at: SendTime, now: Moment) -> Belief {
        let is_checked = self.checked_time.is_some_and(|checked| {
            let steady_sent_at = checked.translate(sent_at);
            let drift = steady_sent_at.abs_diff(now.steady_time);
            steady_sent_at >= self.known_since && drift <= LARGEST_DRIFT
        });
        if is_checked {
            return Belief::Checked;
        }

        self.doubted_until = self.doubted_until.max(sent_at);
        let known_for = now.steady_time.saturating_sub(self.known_since);
        if sent_at < now.clock_time.saturating_sub(known_for) {
            Belief::Refused
        } else {
            Belief::Doubtful
        }
    }

    pub(super) fn has_doubted(&self, sent_at: SendTime) -> bool {
        sent_at <= self.doubted_until
    }
}
