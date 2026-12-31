use chrono::Timelike;
use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::json;

use crate::repeat_as_job::device::requirements::scheduled_moments::read_clock_time;
use crate::support::json_text::read_text;
use crate::support::requirements::fleet_work::{CLAIM_LIMIT, show_run};
use crate::support::requirements::jobs_world::{
    JobsWorld, describe_daily_schedule,
};
use crate::support::requirements::runners_steps::captured;
use crate::support::waiting::wait_for;

const QUIET_HOUR: u32 = 2;
const CANCELLED: &str = "cancelled";

fn create_job_on_machine(
    world: &mut JobsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let time = read_clock_time(&captured(captures, 2)?)?;
    let schedule = describe_daily_schedule(time.hour(), time.minute());
    world.save_job_on(
        &captured(captures, 0)?,
        &captured(captures, 1)?,
        &schedule,
    )
}

fn start_job_on_machine(
    world: &mut JobsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine_name = captured(captures, 0)?;
    let schedule = describe_daily_schedule(QUIET_HOUR, 0);
    world.save_job_on(&machine_name, &captured(captures, 1)?, &schedule)?;
    let start = json!({
        "command": "start_task",
        "task_id": world.saved_job()?.id,
    });
    world.fleet()?.run_on_machine(&machine_name, &start)?;
    Ok(())
}

fn revoke_machine(
    world: &mut JobsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.revoke_machine(&captured(captures, 0)?)
}

fn confirm_job(
    world: &mut JobsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.confirm_job(&captured(captures, 0)?)
}

fn check_no_run(
    world: &mut JobsWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    JobsWorld::let_scheduler_look();
    let run_ids = world.list_run_ids()?;
    if !run_ids.is_empty() {
        return Err(format!("the job started the runs {run_ids:?}"));
    }
    Ok(())
}

fn check_run_cancelled(
    world: &mut JobsWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let run_id = world.wait_for_only_run()?;
    let fleet = world.fleet()?;
    wait_for(CLAIM_LIMIT, "the run to be cancelled", || {
        let run = show_run(fleet, &run_id)?;
        Ok((read_text(&run, "/status")? == CANCELLED).then_some(()))
    })
}

pub const REVOKED_JOB_STEPS: &[StepDefinition<JobsWorld>] = &[
    StepDefinition {
        pattern: "{string} created the job {string} repeating every day at \
                  {word}",
        handler: create_job_on_machine,
    },
    StepDefinition {
        pattern: "{string} started the job {string} by hand",
        handler: start_job_on_machine,
    },
    StepDefinition {
        pattern: "the user revokes {string}",
        handler: revoke_machine,
    },
    StepDefinition {
        pattern: "the user confirms the job {string}",
        handler: confirm_job,
    },
    StepDefinition {
        pattern: "no run of {string} starts",
        handler: check_no_run,
    },
    StepDefinition {
        pattern: "the run of {string} is cancelled",
        handler: check_run_cancelled,
    },
];
