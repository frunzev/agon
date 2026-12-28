use std::time::Duration;

use chrono::{DateTime, TimeDelta, Utc};

use crate::identifiers::DeviceId;
use crate::server_keeping::{
    LeaderContact, ProbeAnswer, is_answering_as_active,
};

pub const LONGEST_WATCH_GAP: TimeDelta = TimeDelta::seconds(60);

#[derive(Clone, Debug)]
pub struct LeaderWatch {
    reached: Option<(DeviceId, DateTime<Utc>)>,
    last_look: DateTime<Utc>,
    watching_since: DateTime<Utc>,
}

impl LeaderWatch {
    #[must_use]
    pub fn begin(now: DateTime<Utc>) -> Self {
        Self {
            reached: None,
            last_look: now,
            watching_since: now,
        }
    }

    pub fn reach(&mut self, server_id: &DeviceId, now: DateTime<Utc>) {
        self.reached = Some((server_id.clone(), now));
        self.last_look = now;
    }

    pub fn forget_copy(&mut self, now: DateTime<Utc>) {
        *self = Self::begin(now);
    }

    pub fn forget_outdated_copy(
        &mut self,
        leader: &DeviceId,
        probes: &[ProbeAnswer],
        now: DateTime<Utc>,
    ) {
        if is_answering_as_active(probes, leader) {
            self.forget_copy(now);
        }
    }

    #[must_use]
    pub fn watched_for(&self, now: DateTime<Utc>) -> Duration {
        let watched = now.signed_duration_since(self.watching_since);
        watched.to_std().unwrap_or_default()
    }

    pub fn look(&mut self, now: DateTime<Utc>) -> Option<LeaderContact> {
        let gap = now.signed_duration_since(self.last_look);
        self.last_look = now;
        if gap < TimeDelta::zero() || gap > LONGEST_WATCH_GAP {
            self.reached = None;
            self.watching_since = now;
        }

        let (server_id, reached_at) = self.reached.as_ref()?;
        let silence = now.signed_duration_since(*reached_at).to_std().ok()?;
        Some(LeaderContact {
            server_id: server_id.clone(),
            silence,
        })
    }
}
