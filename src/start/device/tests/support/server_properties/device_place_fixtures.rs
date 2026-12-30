use agon_modules::devices::{ACCOUNTS, DeviceRole};
use agon_modules::projects::{
    AgentAccess, PROJECTS, Project, Repository, SaveProjectRequest,
};
use agon_modules::workspaces::AddWorkspaceDeviceRequest;
use agon_shared::encryption::DeviceIdentity;
use agon_shared::ids::{DeviceId, WorkspaceId};
use axum::http::StatusCode;
use proptest::prelude::*;

use crate::support::server_properties::deletion_fixtures::workspace_path;
use crate::support::server_properties::fixtures::{
    Account, identity_from_seed, pair_device, sealed_key_for,
};
use crate::support::server_properties::outsider_access_properties::Neighbours;
use crate::support::server_properties::test_client::TestServer;

pub const COMPUTER_SEED: u8 = 41;
pub const FOLDER_PATTERN: &str = "(/[a-z0-9]{1,8}){1,3}";
const DEVICE_NAME: &str = "office-pc";

#[derive(Clone, Copy, Debug)]
pub struct DevicePlace {
    pub is_in_shared: bool,
    pub is_in_other: bool,
}

pub const EVERYWHERE: DevicePlace = DevicePlace {
    is_in_shared: true,
    is_in_other: true,
};

pub fn any_place() -> impl Strategy<Value = DevicePlace> {
    any::<(bool, bool)>().prop_map(|(is_in_shared, is_in_other)| DevicePlace {
        is_in_shared,
        is_in_other,
    })
}

pub async fn add_to_workspace(
    test: &TestServer,
    account: &Account,
    workspace_id: WorkspaceId,
    device_id: &DeviceId,
) -> StatusCode {
    let path = format!("{}/devices", workspace_path(workspace_id));
    let request = AddWorkspaceDeviceRequest {
        device_id: device_id.clone(),
        sealed_workspace_key: sealed_key_for(workspace_id),
    };
    test.post(&account.owner, &path, &request).await.status
}

pub async fn remove_from_workspace(
    test: &TestServer,
    account: &Account,
    workspace_id: WorkspaceId,
    device_id: &DeviceId,
) -> StatusCode {
    let workspace = workspace_path(workspace_id);
    let path = format!("{workspace}/devices/{}", device_id.0);
    test.delete(&account.owner, &path).await.status
}

pub async fn pair_device_in(
    test: &TestServer,
    neighbours: &Neighbours,
    device: &DeviceIdentity,
    role: DeviceRole,
    place: DevicePlace,
) {
    let owner = &neighbours.owner;
    let device_id = device.device_id();
    pair_device(test, owner, device, DEVICE_NAME, role).await;
    if place.is_in_other {
        let other_id = neighbours.other_workspace_id;
        let added = add_to_workspace(test, owner, other_id, &device_id).await;
        assert_eq!(added, StatusCode::OK);
    }
    if !place.is_in_shared {
        let shared_id = owner.workspace_id;
        let removed =
            remove_from_workspace(test, owner, shared_id, &device_id).await;
        assert_eq!(removed, StatusCode::NO_CONTENT);
    }
    test.get(device, ACCOUNTS).await;
}

pub async fn pair_computer(
    test: &TestServer,
    neighbours: &Neighbours,
    place: DevicePlace,
) -> DeviceId {
    let computer = identity_from_seed(COMPUTER_SEED);
    let role = DeviceRole::Runner;
    pair_device_in(test, neighbours, &computer, role, place).await;
    computer.device_id()
}

pub fn folder_on(computer_id: &DeviceId, folder: &str) -> Repository {
    Repository {
        address: format!("local:{}:{folder}", computer_id.0),
        default_branch: "main".to_owned(),
        agent_access: AgentAccess::ReadOnly,
    }
}

pub async fn save_project(
    test: &TestServer,
    account: &Account,
    project: &Project,
) -> StatusCode {
    let request = SaveProjectRequest {
        project: project.clone(),
    };
    test.post(&account.owner, PROJECTS, &request).await.status
}

pub fn expect_for_guest(place: DevicePlace) -> StatusCode {
    if place.is_in_shared && !place.is_in_other {
        return StatusCode::OK;
    }
    StatusCode::FORBIDDEN
}
