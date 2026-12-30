use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

use crate::run_agent::device::runner::gated_agents::{
    GatedAgent, quiet_server,
};
use crate::support::runner::support::TestResult;

const OTHER_RUNNER: &str = "run_agent::device::runner::run_network_properties::\
    test_remove_leftover_networks_property_only_those_of_ended_runners_go";
const SHARED_RUNNER_DATA: &str = "SHARED_RUNNER_DATA";
const SHARED_RECORD: &str = "SHARED_RECORD";
const SEARCH_PATH: &str = "PATH";
const TEMPORARY_FOLDER: &str = "TMPDIR";
const GATE_RECORD: &str = "other-gate.txt";
const START_LIMIT: Duration = Duration::from_secs(60);
const START_POLL: Duration = Duration::from_millis(50);

pub struct OtherRunner {
    process: Child,
    gate_record: PathBuf,
}

impl OtherRunner {
    pub fn start_beside(gated: &GatedAgent) -> TestResult<Self> {
        let temporary = &gated.agent.scenario.folders.temporary;
        let gate_record = gated.name_record(GATE_RECORD);
        let process = Command::new(env::current_exe()?)
            .args([OTHER_RUNNER, "--exact"])
            .env(SHARED_RUNNER_DATA, gated.runner_data())
            .env(SHARED_RECORD, &gate_record)
            .env(SEARCH_PATH, gated.search_path())
            .env(TEMPORARY_FOLDER, temporary.path())
            .stdout(Stdio::null())
            .spawn()?;
        Ok(Self {
            process,
            gate_record,
        })
    }

    pub fn wait_for_gate(&self) -> TestResult<String> {
        let latest_start = Instant::now() + START_LIMIT;
        while !self.gate_record.exists() {
            if Instant::now() > latest_start {
                return Err("the other runner started no agent".into());
            }
            sleep(START_POLL);
        }
        Ok(fs::read_to_string(&self.gate_record)?)
    }
}

impl Drop for OtherRunner {
    fn drop(&mut self) {
        let _kill_outcome = self.process.kill();
        let _exit = self.process.wait();
    }
}

pub fn is_other_runner() -> bool {
    env::var_os(SHARED_RUNNER_DATA).is_some()
}

pub fn run_waiting_agent() -> TestResult<()> {
    let mut gated = GatedAgent::prepare()?;
    gated.search_programs_in(&env::var(SEARCH_PATH)?);
    let configuration = &mut gated.agent.scenario.configuration;
    configuration.hidden_folders.runner_data =
        env::var(SHARED_RUNNER_DATA)?.into();

    let gate_record = env::var(SHARED_RECORD)?;
    gated.agent.run_shell(&format!(
        "printf '%s' \"$HTTPS_PROXY\" > '{gate_record}.new'
         mv '{gate_record}.new' '{gate_record}'
         sleep 60"
    ));
    gated.run_until_removed(quiet_server())?;
    Ok(())
}
