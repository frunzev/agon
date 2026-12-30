use crate::devices::shared::DeviceRole;

#[must_use]
pub fn can_run_tasks(role: DeviceRole) -> bool {
    matches!(role, DeviceRole::Runner | DeviceRole::ClientAndRunner)
}

#[cfg(feature = "runner")]
#[must_use]
pub fn can_decide_approvals(role: DeviceRole) -> bool {
    matches!(role, DeviceRole::Client | DeviceRole::ClientAndRunner)
}
