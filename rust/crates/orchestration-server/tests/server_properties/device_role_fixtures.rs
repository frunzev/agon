use chrono::{DateTime, TimeDelta, Utc};
use orchestration_api::accounts::{
    ChangeDeviceRoleRequest, DeviceRegistration,
};
use orchestration_api::routes::{DEVICE_ROLE, SERVER_GROUP_BACKUP};
use orchestration_core::device::{Device, DeviceKind, DeviceRole};
use orchestration_core::device_grant::GrantedDevice;
use orchestration_core::identifiers::DeviceId;
use orchestration_security::device_grants::sign_device_grant;
use orchestration_security::identity::DeviceIdentity;
use orchestration_server::StoredState;
use proptest::prelude::*;

use crate::fixtures::{Account, create_account, registration_for};
use crate::pairing_fixtures::{approve_session, join_session, start_pairing};
use crate::server_group_fixtures::found_group_on;
use crate::test_client::{TestResponse, TestServer};

pub const DEVICE_PLACE: &str = "{device_id}";

pub fn device_role() -> impl Strategy<Value = DeviceRole> {
    prop_oneof![
        Just(DeviceRole::Client),
        Just(DeviceRole::Runner),
        Just(DeviceRole::ClientAndRunner),
    ]
}

pub fn device_kind() -> impl Strategy<Value = DeviceKind> {
    prop_oneof![Just(DeviceKind::Computer), Just(DeviceKind::Phone)]
}

pub fn read_state(test: &TestServer) -> StoredState {
    test.server.snapshot_state().expect("the state is readable")
}

pub async fn pair_registration(
    test: &TestServer,
    account: &Account,
    registration: &DeviceRegistration,
) -> TestResponse {
    let session = start_pairing(test, account).await;
    join_session(test, &session.code, registration.clone()).await;
    approve_session(test, account, &session.code, registration).await
}

pub async fn pair_device_of_kind(
    test: &TestServer,
    account: &Account,
    identity: &DeviceIdentity,
    role: DeviceRole,
    kind: DeviceKind,
) {
    let registration = DeviceRegistration {
        kind,
        ..registration_for(identity, "second-device", role)
    };
    let paired = pair_registration(test, account, &registration).await;
    assert!(paired.status.is_success(), "{paired:?}");
}

pub async fn create_account_with_second(
    test: &TestServer,
    second: &DeviceIdentity,
    role: DeviceRole,
    kind: DeviceKind,
) -> Account {
    let account = create_account(test).await;
    found_group_on(test, &account);
    pair_device_of_kind(test, &account, second, role, kind).await;
    account
}

pub fn backup_path(device_id: &DeviceId) -> String {
    SERVER_GROUP_BACKUP.replace(DEVICE_PLACE, &device_id.0)
}

pub fn read_device(test: &TestServer, device_id: &DeviceId) -> Device {
    let state = read_state(test);
    let device = state.devices.get(device_id);
    device.expect("the device is known").clone()
}

pub fn next_grant_time(device: &Device) -> DateTime<Utc> {
    let grant = device.grant.as_ref().expect("every device has a grant");
    grant.granted_at + TimeDelta::seconds(1)
}

pub async fn change_role(
    test: &TestServer,
    caller: &DeviceIdentity,
    device_id: &DeviceId,
    role: DeviceRole,
) -> TestResponse {
    let state = read_state(test);
    let known = state.devices.get(device_id);
    let device = known.or_else(|| state.devices.values().next());
    let device = device.expect("the account has a device").clone();
    let granted_at = next_grant_time(&device);
    let changed = Device { role, ..device };
    let granted_device = GrantedDevice::from(&changed);
    let request = ChangeDeviceRoleRequest {
        role,
        grant: sign_device_grant(caller, &granted_device, granted_at),
    };
    send_role_change(test, caller, device_id, &request).await
}

pub async fn send_role_change(
    test: &TestServer,
    caller: &DeviceIdentity,
    device_id: &DeviceId,
    request: &ChangeDeviceRoleRequest,
) -> TestResponse {
    let path = DEVICE_ROLE.replace(DEVICE_PLACE, &device_id.0);
    test.put(caller, &path, request).await
}
