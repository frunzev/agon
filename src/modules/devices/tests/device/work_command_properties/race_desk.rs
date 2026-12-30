use serde_json::{Value, json};

use crate::device::work_command_properties::stalling_account_server;
use crate::support::test_device::TestDevice;

#[derive(Debug)]
pub struct RaceDesk {
    pub server: stalling_account_server::StallingAccountServer,
    pub device: TestDevice,
}

pub fn create_workspace_command(name: &str) -> Value {
    json!({ "command": "create_workspace", "name": name })
}

pub fn open_race_desk() -> Result<RaceDesk, String> {
    let server = stalling_account_server::StallingAccountServer::start()?;
    let device = TestDevice::start()?;
    server.create_account(&device)?;
    Ok(RaceDesk { server, device })
}
