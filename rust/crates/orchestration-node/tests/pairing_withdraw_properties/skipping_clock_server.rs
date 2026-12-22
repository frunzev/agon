use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use chrono::{DateTime, TimeDelta, Utc};
use orchestration_server::Clock;

use crate::support::tampering_server::TamperingServer;

pub type SkippingClockServer = TamperingServer<Arc<SkippingClock>>;

#[derive(Debug, Default)]
pub struct SkippingClock {
    skipped_time: Mutex<TimeDelta>,
}

impl SkippingClock {
    fn set_skipped_time(&self, skipped_time: TimeDelta) {
        *self.lock_skipped_time() = skipped_time;
    }

    fn lock_skipped_time(&self) -> MutexGuard<'_, TimeDelta> {
        self.skipped_time
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

impl Clock for SkippingClock {
    fn now(&self) -> DateTime<Utc> {
        let skipped_time = *self.lock_skipped_time();
        Utc::now() + skipped_time
    }
}

impl SkippingClockServer {
    pub fn start() -> Result<Self, String> {
        let clock = Arc::new(SkippingClock::default());
        let server_clock: Arc<dyn Clock> = clock.clone();
        Self::serve(clock, server_clock, |router| router)
    }

    pub fn run_skipped_ahead<Outcome>(
        &self,
        skipped_time: TimeDelta,
        action: impl FnOnce() -> Outcome,
    ) -> Outcome {
        self.tampering.set_skipped_time(skipped_time);
        let outcome = action();
        self.tampering.set_skipped_time(TimeDelta::zero());
        outcome
    }
}
