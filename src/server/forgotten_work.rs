use std::collections::BTreeSet;

use orchestration_api::work::{ForgottenWork, HeartbeatRequest};
use orchestration_core::workspace::Project;
use orchestration_security::sealing::is_sealed_address;

use crate::stored_state::StoredState;

pub fn find_forgotten_work(
    state: &StoredState,
    heartbeat: &HeartbeatRequest,
) -> ForgottenWork {
    let mut forgotten_tasks = Vec::new();
    for task_id in &heartbeat.held_tasks {
        let is_deleted = state.deleted_tasks.contains(task_id);
        if is_deleted && !state.tasks.contains_key(task_id) {
            forgotten_tasks.push(*task_id);
        }
    }

    let used_addresses = list_addresses(state.projects.values());
    let mut unused_repositories = Vec::new();
    for address in &state.deleted_repositories {
        let may_be_cached = is_sealed_address(address)
            || heartbeat.cached_repositories.contains(address);
        if may_be_cached && !used_addresses.contains(address.as_str()) {
            unused_repositories.push(address.clone());
        }
    }

    ForgottenWork {
        term_number: state.server_group.term_number(),
        forgotten_tasks,
        unused_repositories,
    }
}

pub fn list_addresses<'project>(
    projects: impl Iterator<Item = &'project Project>,
) -> BTreeSet<&'project str> {
    let mut addresses = BTreeSet::new();
    for project in projects {
        for repository in &project.repositories {
            addresses.insert(repository.address.as_str());
        }
    }
    addresses
}
