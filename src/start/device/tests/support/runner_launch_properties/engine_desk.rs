use std::time::{Duration, Instant};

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
use crate::support::simulated_engine::{
    EngineState, PREPARED_IMAGE, READINESS_CALL, SimulatedEngine,
};
use crate::support::test_device::RUNNER_CLAIM_SECONDS;
use crate::support::test_server::TestServer;
use crate::support::waiting::wait_for;

pub const HEARTBEAT_PATH: &str = "/runners/heartbeat";
pub const CLAIM_PATH: &str = "/runners/claim";
pub const RUNNER_LIMIT: Duration = Duration::from_secs(20);
pub const API_KEY: &str = "sk-ant-launch-properties-key";

#[derive(Debug)]
pub struct EngineDesk {
    pub server: TestServer,
    pub runner: NodeProcess,
    pub engine: SimulatedEngine,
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
        "image": PREPARED_IMAGE,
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

pub fn open_engine_desk(
    settings: &Value,
    state: EngineState,
) -> Result<EngineDesk, String> {
    let engine_folder = TempDir::new().map_err(describe)?;
    let engine = SimulatedEngine::in_state(state).map_err(describe)?;
    engine
        .install(engine_folder.path(), None)
        .map_err(describe)?;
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
        engine,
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
            engine,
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
            engine,
            configuration,
            environment,
            _engine_folder: engine_folder,
            _data: data,
        })
    }

    pub fn count_engine_calls(&self) -> usize {
        self.engine.count_calls(READINESS_CALL).unwrap_or_default()
    }

    pub fn read_heartbeats(&self) -> Vec<Value> {
        let timed = self.read_timed_heartbeats().into_iter();
        timed.map(|(_, heartbeat)| heartbeat).collect()
    }

    fn read_timed_heartbeats(&self) -> Vec<(Instant, Value)> {
        let mut heartbeats = Vec::new();
        for request in self.server.recorded_requests() {
            if request.path != HEARTBEAT_PATH {
                continue;
            }
            if let Ok(body) = serde_json::from_slice(&request.body) {
                heartbeats.push((request.answered_at, body));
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

    pub fn wait_for_restart_within(
        &self,
        limit: Duration,
    ) -> Result<Value, String> {
        let usual_pause = Duration::from_secs(RUNNER_CLAIM_SECONDS) * 2;
        wait_for(limit, "a repeated heartbeat", || {
            let heartbeats = self.read_timed_heartbeats();
            let pairs = heartbeats.iter().zip(heartbeats.iter().skip(1));
            let mut repeated = pairs.filter(|(earlier, later)| {
                later.1 == earlier.1 && later.0 - earlier.0 < usual_pause
            });
            Ok(repeated.next().map(|(_, later)| later.1.clone()))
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
