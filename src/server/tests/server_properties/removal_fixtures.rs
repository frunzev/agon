use axum::http::StatusCode;
use orchestration_api::accounts::{RevokeDeviceRequest, revocation_statement};

use crate::fixtures::{Account, identity_from_seed};
use crate::test_client::TestServer;

pub async fn revoke(test: &TestServer, account: &Account, seed: u8) {
    let device_id = identity_from_seed(seed).device_id();
    let statement = revocation_statement(&device_id);
    let request = RevokeDeviceRequest {
        approval_signature: account.owner.sign(&statement),
    };
    let path = format!("/devices/{}/revoke", device_id.0);
    let response = test.post(&account.owner, &path, &request).await;
    assert_eq!(response.status, StatusCode::OK, "{response:?}");
}
