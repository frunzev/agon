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
struct OutageWatch {
    presence: Presence,
    watching_since: DateTime<Utc>,
    now: DateTime<Utc>,
    silence_limit: TimeDelta,
}

impl OutageWatch {
    fn went_out(&self, device_id: &DeviceId) -> bool {
        let last_heard = self
            .presence
            .get(device_id)
            .map_or(self.watching_since, |seen_at| {
                (*seen_at).max(self.watching_since)
            });
        self.is_too_long_ago(last_heard)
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
    let lost_machines =
        server.read(|state| Ok(find_lost_machines(state, &watch)))?;
    let returned_machines =
        server.read(|state| Ok(find_returned_machines(state, &watch)))?;

    let reporter_id = server.device_id();
    for device_id in lost_machines {
        server.apply(&reporter_id, |state, _now| {
            Ok(record_outage(state, device_id))
        })?;
    }
    for device_id in returned_machines {
        server.apply(&reporter_id, |state, _now| {
            Ok(record_return(state, &device_id))
        })?;
    }
    Ok(())
}

fn find_lost_machines(
    state: &StoredState,
    watch: &OutageWatch,
) -> Vec<DeviceId> {
    state
        .devices
        .keys()
        .filter(|device_id| is_watched(state, device_id))
        .filter(|device_id| !state.offline_devices.contains(*device_id))
        .filter(|device_id| watch.went_out(device_id))
        .cloned()
        .collect()
}

fn find_returned_machines(
    state: &StoredState,
    watch: &OutageWatch,
) -> Vec<DeviceId> {
    state
        .offline_devices
        .iter()
        .filter(|device_id| watch.came_back(device_id))
        .cloned()
        .collect()
}

fn is_watched(state: &StoredState, device_id: &DeviceId) -> bool {
    let keeps_backup = state
        .server_group
        .backups_in_order()
        .iter()
        .any(|backup| &backup.membership.device_id == device_id);
    keeps_backup || state.runners.contains_key(device_id)
}

fn record_outage(state: &mut StoredState, device_id: DeviceId) -> Change<()> {
    if !is_watched(state, &device_id) {
        return Change::unchanged(());
    }
    let event_text = format!("{} is offline", name_device(state, &device_id));
    state.offline_devices.insert(device_id);
    Change::recorded((), ChangeTopic::Devices, event_text)
}

fn record_return(state: &mut StoredState, device_id: &DeviceId) -> Change<()> {
    if !state.offline_devices.remove(device_id) {
        return Change::unchanged(());
    }
    let event_text =
        format!("{} is back online", name_device(state, device_id));
    Change::recorded((), ChangeTopic::Devices, event_text)
}
