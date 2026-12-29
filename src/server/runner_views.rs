use agon_modules::workspaces::is_workspace_member;
use agon_shared::ids::DeviceId;
use orchestration_core::device::Runner;

use crate::forgotten_work::list_addresses;
use crate::stored_state::StoredState;

pub fn show_runners_to(
    state: &StoredState,
    device_id: &DeviceId,
) -> Vec<Runner> {
    let mut shown_runners = Vec::new();
    for runner in state.runners.values().cloned() {
        shown_runners.push(show_runner_to(state, device_id, runner));
    }
    shown_runners
}

pub fn show_runner_to(
    state: &StoredState,
    device_id: &DeviceId,
    runner: Runner,
) -> Runner {
    let own_projects = state.projects.values().filter(|project| {
        is_workspace_member(state, device_id, project.workspace_id)
    });
    let own_addresses = list_addresses(own_projects);
    let mut cached_repositories = runner.cached_repositories;
    cached_repositories
        .retain(|address| own_addresses.contains(address.as_str()));
    Runner {
        online: !state.offline_devices.contains(&runner.device_id),
        cached_repositories,
        ..runner
    }
}
