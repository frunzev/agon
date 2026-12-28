use chrono::{DateTime, TimeDelta, Utc};
use orchestration_api::updates::ChangeTopic;
use orchestration_core::identifiers::DeviceId;

use crate::change::Change;
use crate::device_registration::name_device;
use crate::error::ServerError;
use crate::request_ledger::Presence;
use crate::server::Server;
use crate::stored_state::StoredState;

#[derive(Debug)]
pub struct OutageWatch {
    pub presence: Presence,
    pub watching_since: DateTime<Utc>,
    pub now: DateTime<Utc>,
    pub silence_limit: TimeDelta,
}

impl OutageWatch {
    pub fn went_out(&self, device_id: &DeviceId) -> bool {
        let last_heard = self
            .presence
            .get(device_id)
            .map_or(self.watching_since, |seen_at| {
                (*seen_at).max(self.watching_since)
            });
        self.is_too_long_ago(last_heard)
    }

    pub fn hears_anyone(&self) -> bool {
        self.presence
            .keys()
            .any(|device_id| self.came_back(device_id))
    }

    fn came_back(&self, device_id: &DeviceId) -> bool {
        self.presence
            .get(device_id)
            .is_some_and(|seen_at| !self.is_too_long_ago(*seen_at))
    }

    fn is_too_long_ago(&self, moment: DateTime<Utc>) -> bool {
        self.now.signed_duration_since(moment) > self.silence_limit
    }
}

pub fn report_machine_outages(
    server: &Server,
    watching_since: DateTime<Utc>,
) -> Result<(), ServerError> {
    let watch = OutageWatch {
        presence: server.presence_snapshot()?,
        watching_since,
        now: server.now(),
        silence_limit: server.settings().timings.runner_presence_timeout,
    };
    let reporter_id = server.device_id();
    loop {
        let is_outage_found = server.apply(&reporter_id, |state, _now| {
            Ok(record_next_outage(state, &watch))
        })?;
        if !is_outage_found {
            break;
        }
    }
    loop {
        let is_return_found = server.apply(&reporter_id, |state, _now| {
            Ok(record_next_return(state, &watch))
        })?;
        if !is_return_found {
            return Ok(());
        }
    }
}

fn find_lost_machine(
    state: &StoredState,
    watch: &OutageWatch,
) -> Option<DeviceId> {
    state
        .devices
        .keys()
        .filter(|device_id| is_watched(state, device_id))
        .filter(|device_id| !state.offline_devices.contains(*device_id))
        .find(|device_id| watch.went_out(device_id))
        .cloned()
}

fn find_returned_machine(
    state: &StoredState,
    watch: &OutageWatch,
) -> Option<DeviceId> {
    state
        .offline_devices
        .iter()
        .find(|device_id| watch.came_back(device_id))
        .cloned()
}

fn is_watched(state: &StoredState, device_id: &DeviceId) -> bool {
    let keeps_backup = state
        .server_group
        .backups_in_order()
        .iter()
        .any(|backup| &backup.membership.device_id == device_id);
    keeps_backup || state.runners.contains_key(device_id)
}

fn record_next_outage(
    state: &mut StoredState,
    watch: &OutageWatch,
) -> Change<bool> {
    let Some(device_id) = find_lost_machine(state, watch) else {
        return Change::unchanged(false);
    };
    let event_text = format!("{} is offline", name_device(state, &device_id));
    state.offline_devices.insert(device_id);
    Change::recorded(true, ChangeTopic::Devices, event_text)
}

fn record_next_return(
    state: &mut StoredState,
    watch: &OutageWatch,
) -> Change<bool> {
    let Some(device_id) = find_returned_machine(state, watch) else {
        return Change::unchanged(false);
    };
    let event_text =
        format!("{} is back online", name_device(state, &device_id));
    state.offline_devices.remove(&device_id);
    Change::recorded(true, ChangeTopic::Devices, event_text)
}
