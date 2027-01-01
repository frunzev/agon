use std::thread;
use std::time::Duration;

use agon_shared::clock::Clock;
use chrono::{DateTime, TimeDelta, Timelike, Utc};
use serde_json::{Value, json};

use crate::support::json_text::read_text;
use crate::support::kept_keys::copy_kept_keys;
use crate::support::requirements::agon_talk::AgonTalk;
use crate::support::requirements::confirming_work::{
    confirm_shown, find_unconfirmed,
};
use crate::support::requirements::fleet::Fleet;
use crate::support::requirements::fleet_work::{CLAIM_LIMIT, PlannedStep};
use crate::support::requirements::task_agents::TaskAgents;
use crate::support::waiting::wait_for;

const SCHEDULER_PAUSE: Duration = Duration::from_secs(3);
const CLIENT_ROLE: &str = "client";
const START_MARGIN: TimeDelta = TimeDelta::seconds(75);

#[derive(Clone, Debug)]
pub struct SavedJob {
    pub id: String,
    pub saved_at: DateTime<Utc>,
}

#[derive(Debug, Default)]
pub struct JobsWorld {
    pub agents: TaskAgents,
    pub talk: AgonTalk,
    pub steps: Vec<PlannedStep>,
    pub next_moment: Option<DateTime<Utc>>,
    clock_shift_minutes: Option<i64>,
    saved_job: Option<SavedJob>,
}

pub fn describe_daily_schedule(hour: u32, minute: u32) -> Value {
    json!({ "every": "day", "at": { "hour": hour, "minute": minute } })
}

pub fn describe_soonest_schedule() -> Value {
    let start = Utc::now() + START_MARGIN;
    json!({ "every": "hour", "minute": start.minute() })
}

pub fn describe_one_agent() -> Value {
    json!({ "kind": "one_agent", "agent": "claude_code" })
}

fn describe_job(
    fleet: &Fleet,
    title: &str,
    details: &str,
    doer: &Value,
    schedule: &Value,
) -> Value {
    json!({
        "command": "create_job",
        "task": {
            "workspace_id": fleet.workspace_id,
            "project_id": fleet.project_id,
            "title": title,
            "details": details,
            "doer": doer,
            "runs_on": { "kind": "any_free_runner" },
            "agent_place": "local_process",
            "skills": [],
            "uses_automatic_skills": false,
            "approval_policy": "never_ask",
        },
        "schedule": schedule,
    })
}

impl JobsWorld {
    pub fn shift_clocks(&mut self, minutes: i64) -> Result<(), String> {
        match self.clock_shift_minutes.replace(minutes) {
            Some(_) => Err("the clocks changed already".to_owned()),
            None => Ok(()),
        }
    }

    pub fn describe_daily_schedule(&self, hour: u32, minute: u32) -> Value {
        let mut schedule = describe_daily_schedule(hour, minute);
        if let Some(shift_minutes) = self.clock_shift_minutes {
            schedule["clock_changes"] = json!([
                { "at": Utc::now(), "shift_minutes": shift_minutes },
            ]);
        }
        schedule
    }

    pub fn fleet(&mut self) -> Result<&mut Fleet, String> {
        self.agents.fleet()
    }

    pub fn save_job(
        &mut self,
        title: &str,
        details: &str,
        doer: &Value,
        schedule: &Value,
    ) -> Result<(), String> {
        let fleet = self.fleet()?;
        let command = describe_job(fleet, title, details, doer, schedule);
        let job = fleet.run(&command)?;
        self.remember_job(&job)
    }

    pub fn save_job_on(
        &mut self,
        machine_name: &str,
        title: &str,
        schedule: &Value,
    ) -> Result<(), String> {
        let fleet = self.fleet()?;
        fleet.pair_machine(machine_name, CLIENT_ROLE)?;
        let doer = describe_one_agent();
        let command = describe_job(fleet, title, title, &doer, schedule);
        let job = fleet.run_on_machine(machine_name, &command)?;
        self.remember_job(&job)
    }

    pub fn confirm_job(&mut self, title: &str) -> Result<(), String> {
        let fleet = self.fleet()?;
        confirm_shown(fleet, &find_unconfirmed(fleet, title)?)
    }

    pub fn revoke_machine(&mut self, name: &str) -> Result<(), String> {
        let fleet = self.fleet()?;
        let status =
            fleet.run_on_machine(name, &json!({ "command": "status" }))?;
        fleet.run(&json!({
            "command": "revoke_device",
            "device_id": read_text(&status, "/device_id")?,
        }))?;
        Ok(())
    }

    fn remember_job(&mut self, job: &Value) -> Result<(), String> {
        self.saved_job = Some(SavedJob {
            id: read_text(job, "/id")?,
            saved_at: Utc::now(),
        });
        Ok(())
    }

    pub fn saved_job(&self) -> Result<SavedJob, String> {
        self.saved_job
            .clone()
            .ok_or_else(|| "no job was created".to_owned())
    }

    pub fn list_run_ids(&mut self) -> Result<Vec<String>, String> {
        let job_id = self.saved_job()?.id;
        let stored_state = self.fleet()?.server.read_stored_state()?;
        let mut run_ids = Vec::new();
        for record in stored_state.runs.values() {
            if record.run.task_id.0.to_string() == job_id {
                run_ids.push(record.run.id.0.to_string());
            }
        }
        Ok(run_ids)
    }

    pub fn wait_for_only_run(&mut self) -> Result<String, String> {
        let run_ids = wait_for(CLAIM_LIMIT, "the job to start", || {
            let run_ids = self.list_run_ids()?;
            Ok((!run_ids.is_empty()).then_some(run_ids))
        })?;
        let [only_run_id] = run_ids.as_slice() else {
            return Err(format!("the job started the runs {run_ids:?}"));
        };
        Ok(only_run_id.clone())
    }

    pub fn move_clock_to(&self, moment: DateTime<Utc>) {
        let distance = moment - self.agents.clock.now();
        if distance > TimeDelta::zero() {
            self.agents.clock.move_forward(distance);
        }
    }

    pub fn let_scheduler_look() {
        thread::sleep(SCHEDULER_PAUSE);
    }

    pub fn list_audit_events(&mut self) -> Result<Vec<String>, String> {
        let fleet = self.fleet()?;
        let keyring = copy_kept_keys(fleet.client_data_folder())?;
        let stored_state = fleet.server.read_stored_state()?;
        let mut events = Vec::new();
        for entry in &stored_state.audit_log {
            events.push(keyring.open_names_within(&entry.event));
        }
        Ok(events)
    }
}
