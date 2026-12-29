use std::sync::Arc;

use orchestration_api::work::RunAssignment;
use orchestration_node::runner_bridge::NodeRunnerServer;
use serde_json::{Value, json};
use tokio::runtime::Runtime;

use super::command_builders::{PreparedWorkspace, prepare_workspace};
use super::runner_access::{claim_next_assignment, open_runner, test_runtime};

#[derive(Debug)]
pub struct AgonDesk {
    pub prepared: PreparedWorkspace,
    runtime: Runtime,
    runner: Arc<NodeRunnerServer>,
}

fn open_desk() -> Result<AgonDesk, String> {
    let prepared = prepare_workspace()?;
    let runtime = test_runtime()?;
    let runner = open_runner(&prepared)?;
    Ok(AgonDesk {
        prepared,
        runtime,
        runner,
    })
}

pub fn open_desk_or_panic() -> AgonDesk {
    match open_desk() {
        Ok(desk) => desk,
        Err(message) => panic!("the desk of Agon opens: {message}"),
    }
}

impl AgonDesk {
    pub fn find_chat(&self) -> Result<Value, String> {
        let find_command = json!({ "command": "find_agon_chat" });
        self.prepared.device.run(&find_command)
    }

    pub fn claim_chat(&self) -> Result<RunAssignment, String> {
        claim_next_assignment(&self.runner, &self.runtime)
    }
}
