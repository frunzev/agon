use std::cmp::Reverse;

use chrono::{DateTime, Utc};
use orchestration_core::device::{Device, Runner};
use orchestration_core::identifiers::DeviceId;
use orchestration_core::local_folders::parse_local_address;
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct RepositoryHolder {
    pub device_id: DeviceId,
    pub name: String,
    pub last_seen: DateTime<Utc>,
    #[serde(skip)]
    pub online: bool,
}

#[must_use]
pub fn find_repository_holders(
    runners: &[Runner],
    devices: &[Device],
    address: &str,
) -> Vec<RepositoryHolder> {
    let folder_owner = parse_local_address(address)
        .ok()
        .map(|folder| folder.device_id);
    let mut holders = Vec::new();
    for runner in runners {
        let owns_folder = folder_owner.as_ref() == Some(&runner.device_id);
        let has_cached_clone = runner
            .cached_repositories
            .iter()
            .any(|cached| cached == address);
        let holds_copy = owns_folder || has_cached_clone;
        let device = devices
            .iter()
            .find(|device| device.id == runner.device_id && !device.revoked);
        if let (true, Some(device)) = (holds_copy, device) {
            holders.push(RepositoryHolder {
                device_id: device.id.clone(),
                name: device.name.clone(),
                last_seen: device.last_seen,
                online: runner.online,
            });
        }
    }
    holders.sort_by_key(|holder| {
        (Reverse(holder.last_seen), holder.device_id.0.clone())
    });
    holders
}

#[must_use]
pub fn order_file_sources(
    holders: &[RepositoryHolder],
    own_copy: Option<&RepositoryHolder>,
    preferred_runner_id: Option<&DeviceId>,
) -> Vec<RepositoryHolder> {
    let mut reachable = Vec::new();
    if let Some(own_copy) = own_copy {
        reachable.push(own_copy.clone());
    }
    for holder in holders {
        let is_own_copy =
            own_copy.is_some_and(|own| own.device_id == holder.device_id);
        if holder.online && !is_own_copy {
            reachable.push(holder.clone());
        }
    }

    let (mut preferred_first, others): (Vec<_>, Vec<_>) = reachable
        .into_iter()
        .partition(|source| Some(&source.device_id) == preferred_runner_id);
    preferred_first.extend(others);
    preferred_first
}
