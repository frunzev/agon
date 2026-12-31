use agon_modules::devices::{RevokeDeviceRequest, revocation_statement};
use agon_shared::encryption::DeviceIdentity;
use axum::http::StatusCode;

use crate::support::server_properties::fixtures::{
    Account, identity_from_seed,
};
use crate::support::server_properties::test_client::TestServer;

pub async fn revoke(test: &TestServer, account: &Account, seed: u8) {
    revoke_device(test, account, &identity_from_seed(seed)).await;
}

pub async fn revoke_device(
    test: &TestServer,
    account: &Account,
    device: &DeviceIdentity,
) {
    let device_id = device.device_id();
    let statement = revocation_statement(&device_id);
    let request = RevokeDeviceRequest {
        approval_signature: account.owner.sign(&statement),
        kept_devices: None,
    };
    let path = format!("/devices/{}/revoke", device_id.0);
    let response = test.post(&account.owner, &path, &request).await;
    assert_eq!(response.status, StatusCode::OK, "{response:?}");
}
