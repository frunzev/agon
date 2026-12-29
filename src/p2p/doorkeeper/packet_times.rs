use crate::doorkeeper::COPY_LIMIT;
use crate::sealed_datagram::SendTime;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Freshness {
    Newest,
    RecentCopy,
    Late,
}

#[derive(Debug, Default)]
pub(super) struct PacketTimes {
    newest: SendTime,
    newest_heard_at: SendTime,
}

impl PacketTimes {
    pub(super) fn note(
        &mut self,
        sent_at: SendTime,
        now: SendTime,
    ) -> Freshness {
        if sent_at > self.newest {
            self.newest = sent_at;
            self.newest_heard_at = now;
            return Freshness::Newest;
        }

        let is_recent = sent_at + COPY_LIMIT >= self.newest
            && now.abs_diff(self.newest_heard_at) <= COPY_LIMIT;
        if is_recent {
            Freshness::RecentCopy
        } else {
            Freshness::Late
        }
    }

    pub(super) fn forget_later_than(&mut self, checked_time: SendTime) {
        self.newest = self.newest.min(checked_time);
    }
}
