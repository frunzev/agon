use std::sync::Arc;

use orchestration_node::runner_bridge::NodeRunnerServer;
use orchestration_security::identity::DeviceIdentity;

use crate::support::command_builders::{
    PreparedWorkspace, choose_terminals_command,
};
use crate::support::test_device::{StoppedDevice, TestDevice};
use crate::support::two_nodes::{RunnerJoin, pair_runner};

const RUNNER_NAME: &str = "separate-runner";

#[derive(Debug)]
pub struct SeparateRunner {
    pub server: Arc<NodeRunnerServer>,
    pub identity: Arc<DeviceIdentity>,
    pub device: StoppedDevice,
}

pub fn pair_separate_runner(
    prepared: &PreparedWorkspace,
) -> Result<SeparateRunner, String> {
    join_separate_runner(
        &prepared.server.address,
        &prepared.device,
        &prepared.workspace_id,
    )
}

pub fn join_separate_runner(
    server_address: &str,
    client: &TestDevice,
    workspace_id: &str,
) -> Result<SeparateRunner, String> {
    let joining = TestDevice::start()?;
    pair_runner(RunnerJoin {
        server_address,
        client,
        run_on_runner: &|command| joining.run(command),
        workspace_id,
        device_name: RUNNER_NAME,
    })?;
    joining.run(&choose_terminals_command(true))?;
    Ok(SeparateRunner {
        server: Arc::new(joining.open_runner_server()?),
        identity: joining.load_identity()?,
        device: joining.stop(),
    })
}
