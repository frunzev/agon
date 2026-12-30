use chrono::{DateTime, Utc};
use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::json;

use crate::repeat_as_job::device::requirements::scheduled_moments::{
    RepeatedTime, read_clock_time,
};
use crate::support::error_description::describe;
use crate::support::json_text::read_text;
use crate::support::requirements::agent_starts::read_agent_starts;
use crate::support::requirements::agon_edits::plan_edit;
use crate::support::requirements::agon_items::{find_item, list_command};
use crate::support::requirements::fleet_work::{
    PlannedStep, create_signed_workflow, find_step, release_agent, show_run,
    wait_for_step_running_on, wait_for_step_status,
};
use crate::support::requirements::jobs_world::{
    JobsWorld, describe_one_agent, describe_soonest_schedule,
};
use crate::support::requirements::runners_steps::captured;

const RUNNER_NAME: &str = "office-pc";
const JOB_KIND: &str = "job";
const JOB_DETAILS: &str = "Release the app";
const FIRST_AGENT_KEY: &str = "agent-key-1";
const SECOND_AGENT_KEY: &str = "agent-key-2";
const CLAUDE_CODE_PROGRAM: &str = "claude";

fn plan_step(name: &str, agent_key: &str) -> PlannedStep {
    PlannedStep {
        name: name.to_owned(),
        agent_key: agent_key.to_owned(),
    }
}

fn create_workflow_job(
    world: &mut JobsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.steps = vec![
        plan_step("plan", FIRST_AGENT_KEY),
        plan_step("publish", SECOND_AGENT_KEY),
    ];
    let steps = world.steps.clone();
    let workflow_id = create_signed_workflow(world.fleet()?, &steps)?;
    let doer = json!({ "kind": "workflow", "workflow_id": workflow_id });
    let schedule = describe_soonest_schedule();
    world.save_job(&captured(captures, 0)?, JOB_DETAILS, &doer, &schedule)
}

fn create_agent_job(
    world: &mut JobsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let doer = describe_one_agent();
    let schedule = describe_soonest_schedule();
    let title = captured(captures, 0)?;
    world.save_job(&title, FIRST_AGENT_KEY, &doer, &schedule)
}

fn read_next_run_time(
    world: &mut JobsWorld,
    title: &str,
) -> Result<DateTime<Utc>, String> {
    let fleet = world.fleet()?;
    let listing = fleet.run(&list_command(fleet, JOB_KIND))?;
    find_item(JOB_KIND, &listing, title)?;
    let next_run_text = read_text(&listing, "/0/next_run_at")?;
    next_run_text.parse().map_err(describe)
}

fn wait_for_job_start(
    world: &mut JobsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let next_run_at = read_next_run_time(world, &captured(captures, 0)?)?;
    world.move_clock_to(next_run_at);
    world.fleet()?.pair_runner(RUNNER_NAME)?;
    world.wait_for_only_run()?;
    Ok(())
}

fn check_agents_run_in_order(
    world: &mut JobsWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let run_id = world.wait_for_only_run()?;
    let steps = world.steps.clone();
    let fleet = world.fleet()?;
    let device_id = fleet.runner(RUNNER_NAME)?.device_id.clone();
    for (position, step) in steps.iter().enumerate() {
        wait_for_step_running_on(fleet, &run_id, &step.name, &device_id)?;
        let run = show_run(fleet, &run_id)?;
        for later_step in &steps[position + 1..] {
            let shown = find_step(&run, &later_step.name);
            if shown.is_none_or(|shown| shown["status"] != "waiting") {
                return Err(format!("{} did not wait", later_step.name));
            }
        }
        release_agent(fleet, &step.agent_key)?;
        wait_for_step_status(fleet, &run_id, &step.name, "done")?;
    }
    Ok(())
}

fn check_one_agent_runs(
    world: &mut JobsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = captured(captures, 0)?;
    let run_id = world.wait_for_only_run()?;
    let fleet = world.fleet()?;
    let device_id = fleet.runner(RUNNER_NAME)?.device_id.clone();
    let run = show_run(fleet, &run_id)?;
    let step_name = read_text(&run, "/steps/0/name")?;
    wait_for_step_running_on(fleet, &run_id, &step_name, &device_id)?;
    release_agent(fleet, FIRST_AGENT_KEY)?;
    wait_for_step_status(fleet, &run_id, &step_name, "done")?;

    let starts = read_agent_starts(fleet.records_folder(), FIRST_AGENT_KEY)?;
    let [only_start] = starts.as_slice() else {
        return Err(format!("the job started the agents {starts:?}"));
    };
    let is_expected = only_start.program == CLAUDE_CODE_PROGRAM
        && only_start.prompt.contains(&title);
    if !is_expected {
        return Err(format!("the job started {only_start:?}"));
    }
    Ok(())
}

fn change_schedule_through_agon(
    world: &mut JobsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let message = captured(captures, 0)?;
    let job_id = world.saved_job()?.id;
    let fleet = world.agents.fleet()?;
    let listing = fleet.run(&list_command(fleet, JOB_KIND))?;
    let jobs = listing.as_array().cloned().unwrap_or_default();
    let view = jobs
        .iter()
        .find(|view| view["task"]["id"] == job_id.as_str())
        .ok_or("the job is not listed")?;
    let edit = plan_edit(fleet, JOB_KIND, &view["task"])?;
    world
        .talk
        .answer_with_commands(fleet, &message, &[edit.command])?;
    Ok(())
}

fn check_next_run_on_monday(
    world: &mut JobsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let time = read_clock_time(&captured(captures, 1)?)?;
    let expected =
        RepeatedTime::OnMondays { time }.find_next_moment(Utc::now())?;
    let next_run_at = read_next_run_time(world, &captured(captures, 0)?)?;
    if next_run_at != expected {
        return Err(format!("the next run is at {next_run_at}"));
    }
    Ok(())
}

pub const JOB_RUN_STEPS: &[StepDefinition<JobsWorld>] = &[
    StepDefinition {
        pattern: concat!(
            "the user created the job {string} with the workflow ",
            "{string}",
        ),
        handler: create_workflow_job,
    },
    StepDefinition {
        pattern: concat!(
            "the user created the job {string} with one Claude Code ",
            "agent",
        ),
        handler: create_agent_job,
    },
    StepDefinition {
        pattern: "the job {string} starts",
        handler: wait_for_job_start,
    },
    StepDefinition {
        pattern: "every agent of the workflow {string} runs in order",
        handler: check_agents_run_in_order,
    },
    StepDefinition {
        pattern: "one Claude Code agent runs the task {string}",
        handler: check_one_agent_runs,
    },
    StepDefinition {
        pattern: "the user tells Agon {string}",
        handler: change_schedule_through_agon,
    },
    StepDefinition {
        pattern: "the next run of {string} is {word} on the next Monday",
        handler: check_next_run_on_monday,
    },
];
