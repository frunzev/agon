use std::collections::BTreeSet;

use agon_modules::devices::{ACCOUNTS, AccountView};
use agon_modules::workspaces::{
    AddWorkspaceDeviceRequest, ChangeWorkspaceKeyRequest, SealedWorkspaceKey,
};
use agon_shared::encryption::DeviceIdentity;
use agon_shared::ids::{DeviceId, WorkspaceId};
use axum::http::StatusCode;

use crate::support::server_properties::deletion_fixtures::workspace_path;
use crate::support::server_properties::fixtures::{Account, sealed_key_for};
use crate::support::server_properties::saved_state::read_state;
use crate::support::server_properties::test_client::{
    TestResponse, TestServer,
};

pub fn key_of(
    workspace_id: WorkspaceId,
    generation: u64,
) -> SealedWorkspaceKey {
    SealedWorkspaceKey {
        generation,
        ..sealed_key_for(workspace_id)
    }
}

pub fn change_for(
    workspace_id: WorkspaceId,
    expected_generation: u64,
    recipients: &[DeviceId],
) -> ChangeWorkspaceKeyRequest {
    let new_keys = recipients.iter().map(|device_id| {
        let next_generation = expected_generation.wrapping_add(1);
        AddWorkspaceDeviceRequest {
            device_id: device_id.clone(),
            sealed_workspace_key: key_of(workspace_id, next_generation),
        }
    });
    ChangeWorkspaceKeyRequest {
        expected_generation,
        new_keys: new_keys.collect(),
        left_out: Vec::new(),
    }
}

pub async fn send_key_change(
    test: &TestServer,
    sender: &DeviceIdentity,
    workspace_id: WorkspaceId,
    change: &ChangeWorkspaceKeyRequest,
) -> TestResponse {
    let path = format!("{}/key", workspace_path(workspace_id));
    test.put(sender, &path, change).await
}

pub fn list_present_members(
    test: &TestServer,
    workspace_id: WorkspaceId,
) -> Vec<DeviceId> {
    let mut member_ids = Vec::new();
    for device in read_state(test).devices.into_values() {
        if !device.revoked && device.workspaces.contains(&workspace_id) {
            member_ids.push(device.id);
        }
    }
    member_ids
}

pub fn read_generation(
    test: &TestServer,
    device_id: &DeviceId,
    workspace_id: WorkspaceId,
) -> Option<u64> {
    let state = read_state(test);
    let stored = state.workspace_book.find_key(device_id, workspace_id)?;
    Some(stored.generation)
}

pub async fn change_key(
    test: &TestServer,
    account: &Account,
    workspace_id: WorkspaceId,
    expected_generation: u64,
) {
    let members = list_present_members(test, workspace_id);
    let change = change_for(workspace_id, expected_generation, &members);
    let changed =
        send_key_change(test, &account.owner, workspace_id, &change).await;
    assert_eq!(changed.status, StatusCode::NO_CONTENT, "{changed:?}");
}

pub async fn read_account(
    test: &TestServer,
    device: &DeviceIdentity,
) -> AccountView {
    test.get(device, ACCOUNTS).await.json()
}

pub fn list_marked(test: &TestServer) -> BTreeSet<WorkspaceId> {
    let book = read_state(test).workspace_book;
    book.list_needing_new_key().collect()
}

pub fn list_unread(test: &TestServer) -> BTreeSet<DeviceId> {
    let state = read_state(test);
    let mut device_ids: BTreeSet<_> = state.devices.into_keys().collect();
    device_ids.retain(|id| state.workspace_book.has_unread_key(id));
    device_ids
}
