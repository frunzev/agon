use chrono::{TimeDelta, Timelike};
use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::{
    StepDefinition, run_tagged_scenarios,
};
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::{Value, json};

use crate::repeat_as_job::device::requirements::job_run_steps::JOB_RUN_STEPS;
use crate::repeat_as_job::device::requirements::revoked_job_steps::REVOKED_JOB_STEPS;
use crate::repeat_as_job::device::requirements::scheduled_moments::{
    RepeatedTime, read_clock_time,
};
use crate::support::error_description::describe;
pub use crate::support::requirements::bound_features::JOBS_FEATURE;
use crate::support::requirements::bound_features::{
    SERVER_TAG, load_bound_rules,
};
use crate::support::requirements::jobs_world::{
    JobsWorld, describe_one_agent,
};
use crate::support::requirements::machine_communication_steps::join_step_tables;
use crate::support::requirements::runners_steps::captured;

const JOB_DETAILS: &str = "Check everything";
const MINUTES_PER_HOUR: i64 = 60;

fn save_repeating_job(
    world: &mut JobsWorld,
    title: &str,
    schedule: &Value,
) -> Result<(), String> {
    let doer = describe_one_agent();
    world.save_job(title, JOB_DETAILS, &doer, schedule)
}

fn create_hourly_job(
    world: &mut JobsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let minute = captures.numbers.first().ok_or("no minute is named")?;
    let schedule = json!({ "every": "hour", "minute": minute });
    save_repeating_job(world, &captured(captures, 0)?, &schedule)
}

fn create_daily_job(
    world: &mut JobsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let time = read_clock_time(&captured(captures, 1)?)?;
    let schedule = world.describe_daily_schedule(time.hour(), time.minute());
    save_repeating_job(world, &captured(captures, 0)?, &schedule)
}

fn move_clocks_forward(
    world: &mut JobsWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.clock_shift_minutes = Some(MINUTES_PER_HOUR);
    Ok(())
}

fn move_clocks_back(
    world: &mut JobsWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.clock_shift_minutes = Some(-MINUTES_PER_HOUR);
    Ok(())
}

fn create_weekly_job(
    world: &mut JobsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let time = read_clock_time(&captured(captures, 1)?)?;
    let schedule = json!({
        "every": "week",
        "on": "Mon",
        "at": { "hour": time.hour(), "minute": time.minute() },
    });
    save_repeating_job(world, &captured(captures, 0)?, &schedule)
}

fn reach_next_time(
    world: &mut JobsWorld,
    repeated_time: RepeatedTime,
) -> Result<(), String> {
    let saved_at = world.saved_job()?.saved_at;
    let next_moment = repeated_time.find_next_moment(saved_at)?;
    world.move_clock_to(next_moment - TimeDelta::minutes(1));
    JobsWorld::let_scheduler_look();
    let early_run_ids = world.list_run_ids()?;
    if !early_run_ids.is_empty() {
        return Err(format!("the runs {early_run_ids:?} started early"));
    }
    world.move_clock_to(next_moment);
    Ok(())
}

fn reach_time_today(
    world: &mut JobsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let time = read_clock_time(&captured(captures, 0)?)?;
    let minute = time.minute();
    reach_next_time(world, RepeatedTime::Hourly { minute })
}

fn reach_time_tomorrow(
    world: &mut JobsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let at = captured(captures, 0)?;
    reach_next_time(
        world,
        RepeatedTime::Daily {
            time: read_clock_time(&at)?,
        },
    )
}

fn reach_time_on_monday(
    world: &mut JobsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let time = read_clock_time(&captured(captures, 0)?)?;
    reach_next_time(world, RepeatedTime::OnMondays { time })
}

fn check_run_started(
    world: &mut JobsWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.wait_for_only_run()?;
    Ok(())
}

fn keep_job_running(
    world: &mut JobsWorld,
    captures: &StepCaptures,
    table: &DataTable,
) -> Result<(), String> {
    create_daily_job(world, captures, table)?;
    let time = read_clock_time(&captured(captures, 1)?)?;
    let saved_at = world.saved_job()?.saved_at;
    let repeated_time = RepeatedTime::Daily { time };
    let first_moment = repeated_time.find_next_moment(saved_at)?;
    world.move_clock_to(first_moment);
    world.wait_for_only_run()?;
    world.next_moment = Some(first_moment + TimeDelta::days(1));
    Ok(())
}

fn reach_second_time(
    world: &mut JobsWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let next_moment = world.next_moment.ok_or("no next time is known")?;
    world.move_clock_to(next_moment);
    JobsWorld::let_scheduler_look();
    Ok(())
}

fn check_no_second_run(
    world: &mut JobsWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.wait_for_only_run()?;
    Ok(())
}

fn check_audit_log(
    world: &mut JobsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let text = captured(captures, 0)?;
    let events = world.list_audit_events()?;
    if !events.iter().any(|event| event.contains(&text)) {
        return Err(format!("the audit log says {events:?}"));
    }
    Ok(())
}

const SCHEDULE_STEPS: &[StepDefinition<JobsWorld>] = &[
    StepDefinition {
        pattern: "the clocks go forward one hour before the next run",
        handler: move_clocks_forward,
    },
    StepDefinition {
        pattern: "the clocks go back one hour before the next run",
        handler: move_clocks_back,
    },
    StepDefinition {
        pattern: concat!(
            "the user created the job {string} repeating every hour ",
            "at minute {int}",
        ),
        handler: create_hourly_job,
    },
    StepDefinition {
        pattern: concat!(
            "the user created the job {string} repeating every day at ",
            "{word}",
        ),
        handler: create_daily_job,
    },
    StepDefinition {
        pattern: concat!(
            "the user created the job {string} repeating every Monday ",
            "at {word}",
        ),
        handler: create_weekly_job,
    },
    StepDefinition {
        pattern: "the time reaches {word} today",
        handler: reach_time_today,
    },
    StepDefinition {
        pattern: "the time reaches {word} tomorrow",
        handler: reach_time_tomorrow,
    },
    StepDefinition {
        pattern: "the time reaches {word} on the next Monday",
        handler: reach_time_on_monday,
    },
    StepDefinition {
        pattern: "a run of {string} starts",
        handler: check_run_started,
    },
    StepDefinition {
        pattern: "the job {string} is still running at {word}",
        handler: keep_job_running,
    },
    StepDefinition {
        pattern: "the next scheduled time comes",
        handler: reach_second_time,
    },
    StepDefinition {
        pattern: "no second run of {string} starts",
        handler: check_no_second_run,
    },
    StepDefinition {
        pattern: "the audit log says {string}",
        handler: check_audit_log,
    },
    StepDefinition {
        pattern: "the job {string} repeats every day at {word}",
        handler: create_daily_job,
    },
];

pub fn list_job_steps() -> Vec<StepDefinition<JobsWorld>> {
    join_step_tables(&[SCHEDULE_STEPS, JOB_RUN_STEPS, REVOKED_JOB_STEPS])
}

#[test]
fn jobs_server_scenarios_pass() -> Result<(), String> {
    let feature = load_bound_rules(JOBS_FEATURE)?;
    let steps = list_job_steps();
    run_tagged_scenarios(&feature, SERVER_TAG, &steps, JobsWorld::default)
        .map_err(describe)
}
