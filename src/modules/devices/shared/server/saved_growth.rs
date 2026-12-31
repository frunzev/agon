use std::collections::BTreeMap;

use agon_shared::answering::ServerError;
use agon_shared::ids::DeviceId;
use chrono::{DateTime, Utc};

pub const MOST_ADDED_BYTES_A_DAY: usize = 128 * 1024 * 1024;
const HOURS_PER_DAY: i64 = 24;
const SECONDS_PER_HOUR: i64 = 60 * 60;
const TOO_MUCH_ADDED: &str =
    "this device added too much to the app server today";

type AddedByHour = BTreeMap<i64, usize>;

#[derive(Debug, Default)]
pub struct SavedGrowth {
    saved_bytes: usize,
    added: BTreeMap<DeviceId, AddedByHour>,
}

impl SavedGrowth {
    #[must_use]
    pub fn starting_at(saved_bytes: usize) -> Self {
        Self {
            saved_bytes,
            added: BTreeMap::new(),
        }
    }

    pub fn note_size(&mut self, saved_bytes: usize) {
        self.saved_bytes = saved_bytes;
    }

    pub fn count(
        &mut self,
        device_id: &DeviceId,
        next_bytes: usize,
        now: DateTime<Utc>,
    ) -> Result<(), ServerError> {
        let added = next_bytes.saturating_sub(self.saved_bytes);
        if added == 0 {
            return Ok(());
        }
        let hour = now.timestamp().div_euclid(SECONDS_PER_HOUR);
        let by_hour = self.added.entry(device_id.clone()).or_default();
        by_hour.retain(|counted, _| *counted > hour - HOURS_PER_DAY);
        let added_today: usize = by_hour.values().sum();
        if added_today.saturating_add(added) > MOST_ADDED_BYTES_A_DAY {
            return Err(ServerError::Conflict(TOO_MUCH_ADDED.to_owned()));
        }
        *by_hour.entry(hour).or_default() += added;
        Ok(())
    }
}
