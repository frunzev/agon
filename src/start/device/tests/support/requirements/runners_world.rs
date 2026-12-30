use std::collections::BTreeMap;
use std::sync::mpsc::Sender;
use std::time::Duration;

use crate::support::requirements::fleet::Fleet;
use crate::support::requirements::fleet_on_demand::FleetOnDemand;
use crate::support::requirements::fleet_work::{
    PlannedStep, find_step, release_agent, show_run, start_workflow_task,
    wait_for_step_running_on, wait_for_step_status,
};
use crate::support::requirements::listed_runners::{
    pause_runner, resume_runner,
};
use crate::support::requirements::runner_restart_steps::RestartedStep;
use crate::support::requirements::server_outage_steps::CutOffStep;
use crate::support::simulated_engine::SimulatedEngine;

const DEFAULT_STEP_NAME: &str = "work";
const AGENT_KEY_PREFIX: &str = "agent-key-";

#[derive(Clone, Debug)]
struct PlannedStepUse {
    label: String,
    finished_by: Option<String>,
}

#[derive(Clone, Debug)]
pub struct StartedTask {
    pub run_id: String,
    pub steps: Vec<PlannedStep>,
    pub labels: BTreeMap<String, String>,
}

impl StartedTask {
    pub fn step_for_label(&self, label: &str) -> Option<&PlannedStep> {
        let step_name = self.labels.get(label)?;
        self.steps.iter().find(|step| &step.name == step_name)
    }
}

#[derive(Debug, Default)]
pub struct RunnersWorld {
    fleet: FleetOnDemand,
    planned_steps: BTreeMap<String, Vec<PlannedStepUse>>,
    pub tasks: BTreeMap<String, StartedTask>,
    pub last_task_title: Option<String>,
    pub changed_file: Option<(String, String)>,
    pub continued_step: Option<(String, PlannedStep)>,
    pub quitting_time: Option<Duration>,
    pub container_engine: Option<SimulatedEngine>,
    pub restarted_step: Option<RestartedStep>,
    pub cut_off_step: Option<CutOffStep>,
    pub open_app: Option<Sender<()>>,
    next_agent_number: u32,
    is_observing: bool,
}

pub fn convert_label_to_step_name(label: &str) -> String {
    label.to_lowercase().replace(' ', "-")
}

impl RunnersWorld {
    pub fn fleet(&mut self) -> Result<&mut Fleet, String> {
        self.fleet.get_or_start(Fleet::start)
    }

    pub fn start_observing(&mut self) {
        self.is_observing = true;
    }

    pub fn is_observing(&self) -> bool {
        self.is_observing
    }

    pub fn pair_runner(&mut self, name: &str) -> Result<(), String> {
        self.fleet()?.pair_runner(name)
    }

    pub fn device_id_of(&mut self, name: &str) -> Result<String, String> {
        Ok(self.fleet()?.runner(name)?.device_id.clone())
    }

    pub fn task(&self, title: &str) -> Result<&StartedTask, String> {
        self.tasks
            .get(title)
            .ok_or_else(|| format!("the task {title} was never started"))
    }

    pub fn run_id(&self, title: &str) -> Result<String, String> {
        Ok(self.task(title)?.run_id.clone())
    }

    pub fn find_step_at_work(&self) -> Result<(String, PlannedStep), String> {
        let title = self.last_task_title.as_ref().ok_or("no task runs")?;
        Ok((self.run_id(title)?, self.first_unfinished_step(title)?))
    }

    pub fn plan_step(
        &mut self,
        title: &str,
        label: &str,
        finished_by: Option<&str>,
    ) {
        let planned = self.planned_steps.entry(title.to_owned()).or_default();
        planned.push(PlannedStepUse {
            label: label.to_owned(),
            finished_by: finished_by.map(str::to_owned),
        });
    }

    fn next_agent_key(&mut self) -> String {
        self.next_agent_number += 1;
        format!("{AGENT_KEY_PREFIX}{}", self.next_agent_number)
    }

    pub fn plan_only_step(&mut self) -> PlannedStep {
        PlannedStep {
            name: DEFAULT_STEP_NAME.to_owned(),
            agent_key: self.next_agent_key(),
        }
    }

    pub fn start_task(&mut self, title: &str) -> Result<(), String> {
        if self.tasks.contains_key(title) {
            return Ok(());
        }
        let planned =
            self.planned_steps.get(title).cloned().unwrap_or_default();
        let mut labels = BTreeMap::new();
        let mut steps = Vec::new();
        for step_use in &planned {
            let name = convert_label_to_step_name(&step_use.label);
            labels.insert(step_use.label.clone(), name.clone());
            let agent_key = self.next_agent_key();
            steps.push(PlannedStep { name, agent_key });
        }
        if steps.is_empty() {
            steps.push(self.plan_only_step());
        }
        let run_id = start_workflow_task(self.fleet()?, title, &steps)?;
        let started = StartedTask {
            run_id,
            steps,
            labels,
        };
        self.tasks.insert(title.to_owned(), started);
        self.last_task_title = Some(title.to_owned());
        self.finish_planned_steps(title, &planned)
    }

    pub fn start_step_on(
        &mut self,
        runner_name: &str,
        label: &str,
        title: &str,
    ) -> Result<PlannedStep, String> {
        self.pair_runner(runner_name)?;
        self.plan_step(title, label, None);
        self.pause_every_runner()?;
        self.start_task(title)?;
        let step = self.step_for_label(title, label)?;
        self.make_runner_take(runner_name, title, &step.name)?;
        Ok(step)
    }

    pub fn start_task_on(
        &mut self,
        runner_name: &str,
        title: &str,
    ) -> Result<PlannedStep, String> {
        self.pair_runner(runner_name)?;
        self.pause_every_runner()?;
        self.start_task(title)?;
        let step = self.first_unfinished_step(title)?;
        self.make_runner_take(runner_name, title, &step.name)?;
        Ok(step)
    }

    fn finish_planned_steps(
        &mut self,
        title: &str,
        planned: &[PlannedStepUse],
    ) -> Result<(), String> {
        for step_use in planned {
            let Some(runner_name) = &step_use.finished_by else {
                continue;
            };
            let step = self.step_for_label(title, &step_use.label)?;
            self.make_runner_take(runner_name, title, &step.name)?;
            self.pause_every_runner()?;
            let run_id = self.run_id(title)?;
            let fleet = self.fleet()?;
            release_agent(fleet, &step.agent_key)?;
            wait_for_step_status(fleet, &run_id, &step.name, "done")?;
        }
        Ok(())
    }

    pub fn step_for_label(
        &self,
        title: &str,
        label: &str,
    ) -> Result<PlannedStep, String> {
        let task = self.task(title)?;
        let step = task.step_for_label(label);
        step.cloned()
            .ok_or_else(|| format!("the task {title} has no step {label}"))
    }

    pub fn label_running_step(
        &mut self,
        runner_name: &str,
        label: &str,
    ) -> Result<(String, PlannedStep), String> {
        let device_id = self.device_id_of(runner_name)?;
        for (title, task) in &self.tasks {
            let run = show_run(
                self.fleet.started().ok_or("no fleet")?,
                &task.run_id,
            )?;
            for step in &task.steps {
                let shown = find_step(&run, &step.name);
                let is_running_there = shown.is_some_and(|shown| {
                    shown["status"] == "running"
                        && shown["runner"] == device_id.as_str()
                });
                if is_running_there {
                    let title = title.clone();
                    let step = step.clone();
                    if let Some(task) = self.tasks.get_mut(&title) {
                        task.labels
                            .insert(label.to_owned(), step.name.clone());
                    }
                    return Ok((title, step));
                }
            }
        }
        Err(format!("{runner_name} runs no step"))
    }

    pub fn pause_every_runner(&mut self) -> Result<(), String> {
        let fleet = self.fleet()?;
        for runner in fleet.runners.values() {
            if runner.is_alive() {
                pause_runner(fleet, &runner.device_id)?;
            }
        }
        Ok(())
    }

    pub fn resume_every_runner(&mut self) -> Result<(), String> {
        let fleet = self.fleet()?;
        for runner in fleet.runners.values() {
            if runner.is_alive() {
                resume_runner(fleet, &runner.device_id)?;
            }
        }
        Ok(())
    }

    pub fn make_runner_take(
        &mut self,
        runner_name: &str,
        title: &str,
        step_name: &str,
    ) -> Result<(), String> {
        let run_id = self.run_id(title)?;
        let device_id = self.device_id_of(runner_name)?;
        self.pause_every_runner()?;
        let fleet = self.fleet()?;
        resume_runner(fleet, &device_id)?;
        let taking =
            wait_for_step_running_on(fleet, &run_id, step_name, &device_id);
        self.resume_every_runner()?;
        taking
    }

    pub fn first_unfinished_step(
        &self,
        title: &str,
    ) -> Result<PlannedStep, String> {
        let task = self.task(title)?;
        let fleet = self.fleet.started().ok_or("no fleet")?;
        let run = show_run(fleet, &task.run_id)?;
        for step in &task.steps {
            let shown = find_step(&run, &step.name);
            let is_finished =
                shown.is_some_and(|shown| shown["status"] == "done");
            if !is_finished {
                return Ok(step.clone());
            }
        }
        Err(format!("every step of {title} has finished"))
    }
}
