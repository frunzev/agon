use std::collections::BTreeMap;
use std::thread;
use std::time::Duration;

use serde_json::{Value, json};
use tempfile::TempDir;

use crate::support::error_description::describe;
use crate::support::json_text::read_text;
use crate::support::requirements::fleet::Fleet;
use crate::support::requirements::fleet_machines::FleetRunner;
use crate::support::requirements::fleet_on_demand::FleetOnDemand;
use crate::support::requirements::fleet_work::{
    PlannedStep, find_step, show_run, start_workflow_task,
    wait_for_step_running_on,
};
use crate::support::requirements::machine_setup_process::{
    FinishedSetup, SetupProcess,
};
use crate::support::requirements::runner_process::RUNNER_CLAIM_SECONDS;

const ROLE_WORDS: [(&str, &str); 3] = [
    ("Client", "client"),
    ("Runner", "runner"),
    ("Client and runner", "client_and_runner"),
];
const WORK_STEP_NAME: &str = "work";
const AGENT_KEY_PREFIX: &str = "agent-key-";
const TASK_TITLE_PREFIX: &str = "Check ";
const SEVERAL_CLAIMS: Duration = Duration::from_secs(3 * RUNNER_CLAIM_SECONDS);

pub fn convert_role_word(role_word: &str) -> Result<&'static str, String> {
    for (word, wire_role) in ROLE_WORDS {
        if word == role_word {
            return Ok(wire_role);
        }
    }
    Err(format!("the scenario names an unknown role {role_word}"))
}

#[derive(Debug, Default)]
pub struct MachineRolesWorld {
    fleet: FleetOnDemand,
    pub client_name: Option<String>,
    pub installed_machine: Option<String>,
    pub last_paired_machine: Option<String>,
    pub machine_environments: BTreeMap<String, BTreeMap<String, String>>,
    pub machine_folders: BTreeMap<String, TempDir>,
    pub pairing_code: Option<Value>,
    pub setup_process: Option<SetupProcess>,
    pub interrupted_setup: Option<(String, String)>,
    pub finished_setup: Option<FinishedSetup>,
    pub claim_outcome: Option<Result<Value, String>>,
    pub refused_reads: Option<Vec<String>>,
    pub change_outcome: Option<Result<Value, String>>,
    pub pairing_refusal: Option<String>,
    pub second_start_refusal: Option<String>,
    pub lost_registration: Option<FleetRunner>,
    next_agent_number: u32,
    is_observing: bool,
}

impl MachineRolesWorld {
    pub fn fleet(&mut self) -> Result<&mut Fleet, String> {
        match &self.client_name {
            Some(client_name) => self
                .fleet
                .get_or_start(|| Fleet::start_with_client(client_name)),
            None => self.fleet.get_or_start(Fleet::start),
        }
    }

    pub fn start_observing(&mut self) {
        self.is_observing = true;
    }

    pub fn is_observing(&self) -> bool {
        self.is_observing
    }

    pub fn list_devices(&mut self) -> Result<Vec<Value>, String> {
        let devices =
            self.fleet()?.run(&json!({ "command": "list_devices" }))?;
        let listed = devices.as_array().ok_or("the devices are no list")?;
        Ok(listed.clone())
    }

    pub fn find_paired_role(
        &mut self,
        machine_name: &str,
    ) -> Result<String, String> {
        for listed in self.list_devices()? {
            let device = &listed["device"];
            if device["name"] == machine_name {
                let role = device["role"].as_str().unwrap_or_default();
                return Ok(role.to_owned());
            }
        }
        Err(format!("{machine_name} is not paired"))
    }

    pub fn listed_device_id_of(
        &mut self,
        device_name: &str,
    ) -> Result<String, String> {
        for listed in self.list_devices()? {
            if listed["device"]["name"] == device_name {
                return read_text(&listed, "/device/id");
            }
        }
        Err(format!("{device_name} is not listed"))
    }

    pub fn device_id_of(&mut self, name: &str) -> Result<String, String> {
        Ok(self.fleet()?.runner(name)?.device_id.clone())
    }

    pub fn start_check_task(
        &mut self,
        machine_name: &str,
    ) -> Result<(String, PlannedStep), String> {
        self.next_agent_number += 1;
        let step = PlannedStep {
            name: WORK_STEP_NAME.to_owned(),
            agent_key: format!("{AGENT_KEY_PREFIX}{}", self.next_agent_number),
        };
        let title = format!("{TASK_TITLE_PREFIX}{machine_name}");
        let fleet = self.fleet()?;
        let run_id =
            start_workflow_task(fleet, &title, std::slice::from_ref(&step))?;
        Ok((run_id, step))
    }

    pub fn check_machine_takes_runs(
        &mut self,
        machine_name: &str,
    ) -> Result<(), String> {
        let device_id = self.device_id_of(machine_name)?;
        let (run_id, step) = self.start_check_task(machine_name)?;
        let fleet = self.fleet()?;
        wait_for_step_running_on(fleet, &run_id, &step.name, &device_id)
    }

    pub fn check_machine_takes_no_runs(
        &mut self,
        machine_name: &str,
    ) -> Result<(), String> {
        let device_id = self.device_id_of(machine_name)?;
        let (run_id, step) = self.start_check_task(machine_name)?;
        thread::sleep(SEVERAL_CLAIMS);

        let fleet = self.fleet()?;
        let run = show_run(fleet, &run_id)?;
        let claimed_step = find_step(&run, &step.name)
            .filter(|listed| listed["runner"] == device_id.as_str());
        if let Some(claimed_step) = claimed_step {
            return Err(format!("{machine_name} took {claimed_step}"));
        }

        let runners = fleet.run(&json!({
            "command": "list_runners",
            "workspace_id": fleet.workspace_id,
        }))?;
        let listed =
            runners["runners"].as_array().cloned().unwrap_or_default();
        for runner in listed {
            if runner["runner"]["device_id"] == device_id.as_str() {
                return Err(format!("{machine_name} is listed as a runner"));
            }
        }
        Ok(())
    }

    pub fn machine_folder(
        &mut self,
        machine_name: &str,
    ) -> Result<&TempDir, String> {
        if !self.machine_folders.contains_key(machine_name) {
            let folder = TempDir::new().map_err(describe)?;
            self.machine_folders.insert(machine_name.to_owned(), folder);
        }
        self.machine_folders
            .get(machine_name)
            .ok_or_else(|| format!("{machine_name} has no folder"))
    }
}
