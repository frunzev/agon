use std::net::TcpListener;

use agon_modules::devices::{DeviceSession, NodeError};
use agon_modules::tasks::SaveTaskRequest;
use orchestration_requirements::step_pattern::StepCaptures;

use crate::support::requirements::chip_machines::ChipMachine;
use crate::support::requirements::fleet::Fleet;
use crate::support::requirements::fleet_on_demand::FleetOnDemand;
use crate::support::requirements::fleet_work::{
    PlannedStep, STEP_ALLOWED_HOST,
};
use crate::support::requirements::key_change_steps::KeyChange;
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::setup_code_steps::FirstServerStart;
use crate::support::requirements::watched_runs::WatchedRun;
use crate::support::simulated_engine::SimulatedEngine;

const WORK_STEP_NAME: &str = "work";
const AGENT_KEY_PREFIX: &str = "agent-key-";
const SILENT_SITE: AllowedSite = AllowedSite {
    host: STEP_ALLOWED_HOST,
    answers: &["200", "502"],
};
const SIMULATED_SITE: AllowedSite = AllowedSite {
    host: "github.com",
    answers: &["200"],
};

#[derive(Clone, Copy, Debug)]
pub struct AllowedSite {
    pub host: &'static str,
    pub answers: &'static [&'static str],
}

#[derive(Debug)]
pub struct SandboxProbe {
    pub runner_name: String,
    pub step: PlannedStep,
    pub home_file_name: String,
    pub home_file_text: String,
    pub runner_secret: Vec<u8>,
    pub forbidden_host: TcpListener,
}

#[derive(Debug)]
pub struct PrintedSecret {
    pub watched: WatchedRun,
    pub text_before: String,
    pub secret: String,
    pub text_after: String,
}

#[derive(Debug)]
pub struct LockedTask {
    pub session: DeviceSession,
    pub request: SaveTaskRequest,
    pub refused_with: Option<NodeError>,
}

#[derive(Debug, Default)]
pub struct SecureWorld {
    fleet: FleetOnDemand,
    pub chip_machine: Option<ChipMachine>,
    pub fresh_runner: Option<String>,
    pub sandbox_engine: Option<SimulatedEngine>,
    pub refused_run: Option<WatchedRun>,
    pub sandbox_probe: Option<SandboxProbe>,
    pub sandbox_run: Option<WatchedRun>,
    pub github_token: Option<String>,
    pub printed_secret: Option<PrintedSecret>,
    pub shown_log: Option<Vec<String>>,
    pub token_run: Option<WatchedRun>,
    pub key_change: Option<KeyChange>,
    pub locked_task: Option<LockedTask>,
    pub first_server_start: Option<FirstServerStart>,
    next_agent_number: u32,
}

pub fn pair_named_runner(
    world: &mut SecureWorld,
    captures: &StepCaptures,
) -> Result<String, String> {
    let runner_name = captured(captures, 0)?;
    world.fleet()?.pair_runner(&runner_name)?;
    Ok(runner_name)
}

impl SecureWorld {
    pub fn fleet(&mut self) -> Result<&mut Fleet, String> {
        self.fleet.get_or_start(Fleet::start)
    }

    pub fn allowed_site(&self) -> AllowedSite {
        match self.sandbox_engine {
            Some(_) => SIMULATED_SITE,
            None => SILENT_SITE,
        }
    }

    pub fn plan_step(&mut self) -> PlannedStep {
        self.next_agent_number += 1;
        PlannedStep {
            name: WORK_STEP_NAME.to_owned(),
            agent_key: format!("{AGENT_KEY_PREFIX}{}", self.next_agent_number),
        }
    }
}
