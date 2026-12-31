use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::{Value, json};
use tempfile::TempDir;

use crate::support::build_box::{
    BuildBox, build_search_path_from, configure_build_box, start_build_box,
};
use crate::support::error_description::describe;
use crate::support::node_process::{
    EnvironmentVariable, NodeProcess, ProcessSetup,
};
use crate::support::own_runners::list_own_runners;
use crate::support::runner_host_properties::engine_scripts::{
    EngineAnswers, EngineManner, read_calls, write_engine,
};
use crate::support::test_server::TestServer;
use crate::support::waiting::wait_for;

pub const HEARTBEAT_PATH: &str = "/runners/heartbeat";
pub const CLAIM_PATH: &str = "/runners/claim";
pub const RUNNER_LIMIT: Duration = Duration::from_secs(20);
pub const READY_ENGINE: EngineAnswers = EngineAnswers {
    info_exit_code: 0,
    image_exit_code: 0,
};
pub const MISSING_IMAGE: EngineAnswers = EngineAnswers {
    info_exit_code: 0,
    image_exit_code: 1,
};
pub const STOPPED_ENGINE: EngineAnswers = EngineAnswers {
    info_exit_code: 1,
    image_exit_code: 1,
};
pub const API_KEY: &str = "sk-ant-launch-properties-key";
pub const IMAGE: &str = "agents-orchestration-runner:sandbox-2";
const ENGINE_PROGRAM: &str = "docker";

#[derive(Debug)]
pub struct EngineDesk {
    pub server: TestServer,
    pub runner: NodeProcess,
    engine_path: PathBuf,
    configuration: Value,
    environment: Vec<EnvironmentVariable>,
    _engine_folder: TempDir,
    _data: TempDir,
}

pub fn local_sandbox() -> Value {
    json!({ "kind": "local_process" })
}

pub fn container_sandbox(allowed_hosts: &[String]) -> Value {
    json!({
        "kind": "container",
        "engine": ENGINE_PROGRAM,
        "image": IMAGE,
        "allowed_hosts": allowed_hosts,
    })
}

pub fn runner_settings(sandbox: &Value, labels: &[String]) -> Value {
    json!({
        "labels": labels,
        "slot_capacity": 1,
        "sandbox": sandbox,
    })
}

pub fn write_docker(
    folder: &Path,
    answers: EngineAnswers,
) -> Result<PathBuf, String> {
    let written = write_engine(folder, answers, EngineManner::Plain)?;
    let docker_path = folder.join(ENGINE_PROGRAM);
    fs::rename(written, &docker_path).map_err(describe)?;
    Ok(docker_path)
}

pub fn open_engine_desk(
    settings: &Value,
    answers: EngineAnswers,
) -> Result<EngineDesk, String> {
    let engine_folder = TempDir::new().map_err(describe)?;
    let engine_path = write_docker(engine_folder.path(), answers)?;
    let data = TempDir::new().map_err(describe)?;
    let mut configuration = configure_build_box(data.path());
    configuration["runner"] = settings.clone();
    let search_path = build_search_path_from(engine_folder.path())?;
    let BuildBox {
        server,
        runner,
        environment,
    } = start_build_box(&configuration, search_path)?;
    Ok(EngineDesk {
        server,
        runner,
        engine_path,
        configuration,
        environment,
        _engine_folder: engine_folder,
        _data: data,
    })
}

impl EngineDesk {
    pub fn restart(self) -> Result<Self, String> {
        let Self {
            server,
            runner,
            engine_path,
            configuration,
            environment,
            _engine_folder: engine_folder,
            _data: data,
        } = self;
        runner.stop()?;
        let fresh_runner = NodeProcess::start(&ProcessSetup {
            configuration: &configuration,
            environment: &environment,
        })?;
        Ok(Self {
            server,
            runner: fresh_runner,
            engine_path,
            configuration,
            environment,
            _engine_folder: engine_folder,
            _data: data,
        })
    }

    pub fn count_engine_calls(&self) -> usize {
        read_calls(&self.engine_path).len()
    }

    pub fn read_heartbeats(&self) -> Vec<Value> {
        let mut heartbeats = Vec::new();
        for request in self.server.recorded_requests() {
            if request.path != HEARTBEAT_PATH {
                continue;
            }
            if let Ok(body) = serde_json::from_slice(&request.body) {
                heartbeats.push(body);
            }
        }
        heartbeats
    }

    pub fn wait_for_heartbeat_after(
        &self,
        seen_count: usize,
    ) -> Result<Value, String> {
        self.wait_for_heartbeat_within(seen_count, RUNNER_LIMIT)
    }

    pub fn wait_for_heartbeat_within(
        &self,
        seen_count: usize,
        limit: Duration,
    ) -> Result<Value, String> {
        wait_for(limit, "a new heartbeat", || {
            let heartbeats = self.read_heartbeats();
            Ok(heartbeats.get(seen_count).cloned())
        })
    }

    pub fn wait_for_offers(&self, expected: &Value) -> Result<(), String> {
        wait_for(RUNNER_LIMIT, "a heartbeat with the offers", || {
            let heartbeats = self.read_heartbeats();
            let last = heartbeats.last().map(|heartbeat| &heartbeat["offers"]);
            Ok((last == Some(expected)).then_some(()))
        })
    }

    pub fn choose_offers(&self, offers: &Value) -> Result<Value, String> {
        self.runner.run(&json!({
            "command": "choose_agent_offers",
            "offers": offers,
            "accepts_danger": true,
        }))
    }

    pub fn save_api_key(&self) -> Result<Value, String> {
        self.runner.run(&json!({
            "command": "save_agent_api_key",
            "api_key": API_KEY,
        }))
    }

    pub fn read_status(&self) -> Result<Value, String> {
        self.runner.run(&json!({ "command": "status" }))
    }

    pub fn list_checked_offers(&self) -> Result<Value, String> {
        let runners = list_own_runners(|command| self.runner.run(command))?;
        Ok(runners["this_device_offers"].clone())
    }
}
