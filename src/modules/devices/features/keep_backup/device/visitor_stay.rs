use std::time::{Duration, Instant};

pub const VISITOR_FAREWELL: Duration = Duration::from_secs(5);

#[derive(Clone, Copy, Debug, Default)]
pub struct VisitorStay {
    uninvited_since: Option<Instant>,
}

impl VisitorStay {
    #[must_use]
    pub fn is_over(&mut self, is_invited: bool, now: Instant) -> bool {
        if is_invited {
            self.uninvited_since = None;
            return false;
        }
        let uninvited_since = *self.uninvited_since.get_or_insert(now);
        now.duration_since(uninvited_since) >= VISITOR_FAREWELL
    }
}
