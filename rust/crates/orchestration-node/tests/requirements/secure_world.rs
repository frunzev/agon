use std::collections::BTreeSet;
use std::net::TcpListener;

use orchestration_requirements::step_pattern::StepCaptures;

use crate::fleet::Fleet;
use crate::fleet_on_demand::FleetOnDemand;
use crate::fleet_work::PlannedStep;
use crate::runners_steps::captured;
use crate::watched_runs::WatchedRun;

const WORK_STEP_NAME: &str = "work";
const AGENT_KEY_PREFIX: &str = "agent-key-";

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

#[derive(Debug, Default)]
pub struct SecureWorld {
    fleet: FleetOnDemand,
    pub machines_with_secure_hardware: BTreeSet<String>,
    pub paired_runner: Option<String>,
    pub fresh_runner: Option<String>,
    pub sandbox_probe: Option<SandboxProbe>,
    pub github_token: Option<String>,
    pub printed_secret: Option<PrintedSecret>,
    pub shown_log: Option<Vec<String>>,
    pub token_run: Option<WatchedRun>,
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
    pub fn printing_github_token(github_token: String) -> Self {
        Self {
            github_token: Some(github_token),
            ..Self::default()
        }
    }

    pub fn fleet(&mut self) -> Result<&mut Fleet, String> {
        self.fleet.get_or_start(Fleet::start)
    }

    pub fn plan_step(&mut self) -> PlannedStep {
        self.next_agent_number += 1;
        PlannedStep {
            name: WORK_STEP_NAME.to_owned(),
            agent_key: format!("{AGENT_KEY_PREFIX}{}", self.next_agent_number),
        }
    }
}
