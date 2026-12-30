use agon_start_device::node_runtime::NodeRuntime;
use proptest::test_runner::TestCaseError;
use serde_json::Value;
use tempfile::TempDir;

use crate::support::free_port::pick_free_port;
use crate::support::node_leftover_properties::hosting_problem_steps::read_status_on;
use crate::support::property_failure::fail;
use crate::support::server_hosting_backup_properties::runtime_steps::{
    host_on, start_runtime,
};

#[derive(Debug)]
pub struct HostingFolder {
    pub data_directory: TempDir,
    pub port: u16,
}

impl HostingFolder {
    pub fn create() -> Result<Self, TestCaseError> {
        Ok(Self {
            data_directory: TempDir::new().map_err(fail)?,
            port: pick_free_port().map_err(fail)?,
        })
    }

    pub fn start(&self) -> Result<NodeRuntime, TestCaseError> {
        start_runtime(self.data_directory.path(), self.port).map_err(fail)
    }

    pub fn start_hosting(&self) -> Result<NodeRuntime, TestCaseError> {
        let runtime = self.start()?;
        host_on(&runtime).map_err(fail)?;
        Ok(runtime)
    }

    pub fn host_and_stop(&self) -> Result<Value, TestCaseError> {
        let runtime = self.start_hosting()?;
        read_status_on(&runtime).map_err(fail)
    }

    pub fn restart_and_read_status(&self) -> Result<Value, TestCaseError> {
        let runtime = self.start()?;
        read_status_on(&runtime).map_err(fail)
    }
}
