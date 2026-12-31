use std::fs;

use agon_modules::devices::StoredState;
use agon_modules::tasks::Task;
use serde_json::{Value, json};

use crate::support::error_description::describe;
use crate::support::json_text::read_text;
use crate::support::requirements::agent_starts::read_agent_starts;
use crate::support::requirements::fleet::Fleet;
use crate::support::requirements::fleet_work::{
    TASK_DETAILS, create_workflow_task, wait_for_step_status,
};
use crate::support::requirements::fleet_workflows::{
    describe_task_with_workflow, sign_workflow, start_created_task,
};
use crate::support::requirements::watched_runs::plan_watched_step;

const FAILED_STATUS: &str = "failed";
pub const CHANGED_DETAILS: &str = "Work on the task differently";

pub fn rewrite_workspaces(
    state: &mut StoredState,
    change: impl Fn(&mut Value),
) -> Result<(), String> {
    let mut stored = serde_json::to_value(&*state).map_err(describe)?;
    let workspaces = stored["workspaces"].as_object_mut();
    for workspace in workspaces.ok_or("no workspaces")?.values_mut() {
        change(workspace);
    }
    *state = serde_json::from_value(stored).map_err(describe)?;
    Ok(())
}

#[derive(Debug, Default)]
pub struct ConfirmWorkWorld {
    fleet: Option<Fleet>,
    pub task: Option<SavedTask>,
    pub run_id: Option<String>,
    pub older_task: Option<Task>,
    pub shown: Option<Value>,
    pub refusal: Option<String>,
}

#[derive(Clone, Debug)]
pub struct SavedTask {
    pub title: String,
    pub task_id: String,
    pub workflow_id: String,
}

impl ConfirmWorkWorld {
    pub fn fleet(&mut self) -> Result<&mut Fleet, String> {
        if self.fleet.is_none() {
            self.fleet = Some(Fleet::start()?);
        }
        self.fleet
            .as_mut()
            .ok_or_else(|| "the fleet is missing".into())
    }

    pub fn task(&self, title: &str) -> Result<SavedTask, String> {
        let saved = self.task.clone().filter(|task| task.title == title);
        saved.ok_or_else(|| format!("the task {title} is not saved"))
    }

    pub fn only_task(&self) -> Result<SavedTask, String> {
        self.task.clone().ok_or_else(|| "no task is saved".into())
    }

    pub fn save_task(&mut self, title: &str) -> Result<(), String> {
        let step = plan_watched_step();
        let fleet = self.fleet()?;
        let task_id =
            create_workflow_task(fleet, title, TASK_DETAILS, &[step])?;
        let state = fleet.server.read_stored_state()?;
        let workflow_id = state.workflows.keys().next();
        let workflow_id = workflow_id.ok_or("no workflow is saved")?;
        self.task = Some(SavedTask {
            title: title.to_owned(),
            task_id,
            workflow_id: workflow_id.0.to_string(),
        });
        Ok(())
    }

    pub fn start_task(&mut self) -> Result<(), String> {
        let task = self.only_task()?;
        let run_id = start_created_task(self.fleet()?, &task.task_id)?;
        self.run_id = Some(run_id);
        Ok(())
    }

    pub fn change_details(&mut self) -> Result<(), String> {
        let task = self.only_task()?;
        let fleet = self.fleet()?;
        let changed = describe_task_with_workflow(
            fleet,
            &task.title,
            CHANGED_DETAILS,
            &task.workflow_id,
        );
        fleet.run(&json!({
            "command": "update_task",
            "task_id": task.task_id,
            "task": changed,
        }))?;
        Ok(())
    }

    pub fn sign_workflow(&mut self) -> Result<(), String> {
        let task = self.only_task()?;
        sign_workflow(self.fleet()?, &task.workflow_id)
    }

    pub fn read_stored_task(&mut self) -> Result<Task, String> {
        let state = self.fleet()?.server.read_stored_state()?;
        let task = state.tasks.into_values().next();
        task.ok_or_else(|| "no task is stored".into())
    }

    pub fn rewrite(
        &mut self,
        change: impl FnOnce(&mut StoredState) -> Result<(), String>,
    ) -> Result<(), String> {
        let mut outcome = Ok(());
        self.fleet()?
            .server
            .rewrite_state(|state| outcome = change(state))?;
        outcome
    }

    pub fn wait_for_refused_run(&mut self) -> Result<String, String> {
        let run_id = self.run_id.clone().ok_or("the task did not start")?;
        let step = plan_watched_step();
        let fleet = self.fleet()?;
        let run =
            wait_for_step_status(fleet, &run_id, &step.name, FAILED_STATUS)?;
        read_text(&run, "/failure/reason")
    }

    pub fn count_agent_starts(&mut self) -> Result<usize, String> {
        let agent_key = plan_watched_step().agent_key;
        let records = self.fleet()?.records_folder();
        Ok(read_agent_starts(records, &agent_key)?.len())
    }

    pub fn forget_agent_starts(&mut self) -> Result<(), String> {
        let agent_key = plan_watched_step().agent_key;
        let agent_folder = self.fleet()?.records_folder().join(agent_key);
        fs::remove_dir_all(agent_folder).map_err(describe)
    }
}
