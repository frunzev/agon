use std::collections::BTreeSet;

use agon_modules::workspaces::WorkspaceKeyring;
use orchestration_api::work::{ForgottenWork, HeartbeatRequest};
use orchestration_core::workspace::Repository;

use crate::node::DeviceSession;
use crate::node_error::NodeError;

pub(super) async fn send_sealed_heartbeat(
    session: &DeviceSession,
    heartbeat: &HeartbeatRequest,
) -> Result<ForgottenWork, NodeError> {
    let client = session.client();
    let cached = &heartbeat.cached_repositories;
    if cached.is_empty() {
        let answer = client.send_heartbeat(heartbeat).await?;
        return Ok(ForgottenWork {
            unused_repositories: Vec::new(),
            ..answer
        });
    }

    let stored_projects = client.list_projects().await?;
    let stored_repositories: Vec<Repository> = stored_projects
        .into_iter()
        .flat_map(|project| project.repositories)
        .collect();
    let keyring = &session.keyring;
    let request = HeartbeatRequest {
        cached_repositories: list_stored_addresses(
            keyring,
            &stored_repositories,
            cached,
        ),
        ..heartbeat.clone()
    };
    let answer = client.send_heartbeat(&request).await?;

    let used = stored_repositories.iter();
    let used_addresses: BTreeSet<String> = used
        .filter_map(|used| keyring.open_address(&used.address).ok())
        .collect();
    let deleted = answer.unused_repositories.iter();
    let unused_repositories = deleted
        .filter_map(|deleted| keyring.open_address(deleted).ok())
        .filter(|address| !used_addresses.contains(address))
        .collect();
    Ok(ForgottenWork {
        unused_repositories,
        ..answer
    })
}

fn list_stored_addresses(
    keyring: &WorkspaceKeyring,
    stored_repositories: &[Repository],
    cached: &[String],
) -> Vec<String> {
    let mut stored_addresses = Vec::new();
    for repository in stored_repositories {
        let opened = keyring.open_address(&repository.address);
        if opened.is_ok_and(|address| cached.contains(&address)) {
            stored_addresses.push(repository.address.clone());
        }
    }
    stored_addresses
}
