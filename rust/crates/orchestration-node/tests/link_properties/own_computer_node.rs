use std::net::{Ipv4Addr, TcpListener};

use orchestration_node::node_configuration::NodeConfiguration;
use orchestration_node::node_runtime::NodeRuntime;
use serde_json::{Value, json};
use tempfile::TempDir;

use crate::support::error_description::describe;
use crate::support::runtime_commands::run_on_runtime;
use crate::support::runtime_configuration::configure_runtime_node;

const ANY_FREE_PORT: u16 = 0;

#[derive(Debug)]
pub struct OwnComputerNode {
    runtime: NodeRuntime,
    data_directory: TempDir,
    app_server_port: u16,
}

impl OwnComputerNode {
    pub fn start() -> Result<Self, String> {
        let data_directory = TempDir::new().map_err(describe)?;
        let app_server_port = pick_free_port()?;
        Self::start_in(data_directory, app_server_port)
    }

    pub fn restart(self) -> Result<Self, String> {
        let Self {
            runtime,
            data_directory,
            app_server_port,
        } = self;
        drop(runtime);
        Self::start_in(data_directory, app_server_port)
    }

    pub fn run(&self, command: &Value) -> Result<Value, String> {
        run_on_runtime(&self.runtime, command)
    }

    fn start_in(
        data_directory: TempDir,
        app_server_port: u16,
    ) -> Result<Self, String> {
        let mut configuration = configure_runtime_node(data_directory.path());
        configuration["app_server_port"] = json!(app_server_port);
        let runtime = NodeConfiguration::from_json(&configuration.to_string())
            .and_then(|choices| NodeRuntime::start_on_hardware(&choices, None))
            .map_err(describe)?;
        Ok(Self {
            runtime,
            data_directory,
            app_server_port,
        })
    }
}

fn pick_free_port() -> Result<u16, String> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, ANY_FREE_PORT))
        .map_err(describe)?;
    Ok(listener.local_addr().map_err(describe)?.port())
}
