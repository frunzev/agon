use serde_json::Value;

use super::test_device::TestDevice;
use super::test_server::TestServer;

#[derive(Debug)]
pub struct ReachableWorkspace {
    pub server: TestServer,
    pub device: TestDevice,
    pub account: Value,
}

pub fn prepare_workspace_with(device: TestDevice) -> ReachableWorkspace {
    let Ok(server) = TestServer::start() else {
        panic!("the app server starts");
    };
    let account = device.create_account(&server, "acme");
    let Ok(account) = account else {
        panic!("the account is created: {account:?}");
    };
    ReachableWorkspace {
        server,
        device,
        account,
    }
}

pub fn start_reachable_workspace() -> ReachableWorkspace {
    let Ok(device) = TestDevice::start() else {
        panic!("the device starts");
    };
    prepare_workspace_with(device)
}
