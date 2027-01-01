use std::slice;

use agon_modules::agents::{SandboxSettings, detect_sandbox, list_sites};
use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;

use crate::support::error_description::describe;
use crate::support::requirements::agent_programs::install_program;
use crate::support::requirements::agent_starts::read_agent_starts;
use crate::support::requirements::fleet::Fleet;
use crate::support::requirements::fleet_work::{
    CLAIM_LIMIT, STEP_ALLOWED_HOST, show_run, start_workflow_task,
};
use crate::support::requirements::protection_steps::fresh_runner_name;
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::secure_world::{
    SecureWorld, pair_named_runner,
};
use crate::support::requirements::task_place_steps::{
    choose_only_offer, read_place,
};
use crate::support::requirements::watched_runs::WatchedRun;
use crate::support::simulated_engine::{
    ENGINE_FILE_NAME, RecordedCreation, SimulatedEngine,
};
use crate::support::waiting::wait_for;

const FAILED_STATUS: &str = "failed";
const LENT_KEYS_SETTING: &str = "ssh.agentForwardingEnabled";
const SWITCHED_ON: &str = "true";
const DENIAL_OPTION: &str = "--deny-network";
const PLACES_NEAR_BY: [&str; 12] = [
    "localhost",
    "host.docker.internal",
    "0.0.0.0/8",
    "10.0.0.0/8",
    "100.64.0.0/10",
    "127.0.0.0/8",
    "169.254.0.0/16",
    "172.16.0.0/12",
    "192.168.0.0/16",
    "198.18.0.0/15",
    "224.0.0.0/3",
    "::/0",
];
const OPEN_NETWORK_REASON: &str = "the reachable sites cannot be limited";
const LENDING_REASON: &str = "would lend things of this computer";

fn choose_agent_place(
    world: &mut SecureWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let runner_name = pair_named_runner(world, captures)?;
    let place = read_place(&captured(captures, 1)?)?;
    let fleet = world.fleet()?;
    let engine = install_simulated_engine(fleet, &runner_name)?;

    fleet.agent_place = place;
    choose_only_offer(fleet, &runner_name, place)?;
    world.sandbox_engine = Some(engine);
    world.fresh_runner = Some(runner_name);
    Ok(())
}

pub fn install_simulated_engine(
    fleet: &Fleet,
    runner_name: &str,
) -> Result<SimulatedEngine, String> {
    let engine = SimulatedEngine::new().map_err(describe)?;
    let home = fleet.runner(runner_name)?.home.path();
    let program = engine.describe_program(Some(fleet.records_folder()));
    install_program(home, ENGINE_FILE_NAME, &program)?;
    Ok(engine)
}

pub fn sandbox_engine(
    world: &SecureWorld,
) -> Result<&SimulatedEngine, String> {
    let engine = world.sandbox_engine.as_ref();
    engine.ok_or_else(|| "no runner runs agents in the sandbox".to_owned())
}

pub fn list_task_sandboxes(
    world: &SecureWorld,
) -> Result<Vec<RecordedCreation>, String> {
    let created = sandbox_engine(world)?.read_creations().map_err(describe)?;
    if created.is_empty() {
        return Err("no agent worked in the sandbox".to_owned());
    }
    Ok(created)
}

fn check_only_allowed_sites(
    world: &mut SecureWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let SandboxSettings::Container {
        mut allowed_hosts, ..
    } = detect_sandbox()
    else {
        return Err("no sandbox is prepared for agents".to_owned());
    };
    allowed_hosts.push(STEP_ALLOWED_HOST.to_owned());
    let allowed_sites = list_sites(&allowed_hosts);
    for sandbox in list_task_sandboxes(world)? {
        if sandbox.sites != allowed_sites {
            return Err(format!("the sandbox reaches {:?}", sandbox.sites));
        }
    }
    Ok(())
}

fn check_nothing_near_by(
    world: &mut SecureWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    for sandbox in list_task_sandboxes(world)? {
        for place in PLACES_NEAR_BY {
            if !sandbox.has_pair(DENIAL_OPTION, place) {
                return Err(format!("the sandbox may reach {place}"));
            }
        }
    }
    Ok(())
}

fn check_nothing_left(
    world: &mut SecureWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let engine = sandbox_engine(world)?;
    wait_for(CLAIM_LIMIT, "the sandbox to be gone", || {
        let left = engine.list_working_machines().map_err(describe)?;
        Ok(left.is_empty().then_some(()))
    })
}

fn leave_network_open(
    world: &mut SecureWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let engine = sandbox_engine(world)?;
    engine.leave_network_open().map_err(describe)
}

fn lend_the_keys(
    world: &mut SecureWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let engine = sandbox_engine(world)?;
    engine
        .insist_on(LENT_KEYS_SETTING, SWITCHED_ON)
        .map_err(describe)
}

fn start_task_on_runner(
    world: &mut SecureWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let step = world.plan_step();
    let steps = slice::from_ref(&step);
    let title = captured(captures, 0)?;
    let run_id = start_workflow_task(world.fleet()?, &title, steps)?;
    world.refused_run = Some(WatchedRun {
        title,
        run_id,
        runner_name: fresh_runner_name(world)?,
        step,
    });
    Ok(())
}

fn refused_run(world: &SecureWorld) -> Result<WatchedRun, String> {
    let refused = world.refused_run.clone();
    refused.ok_or_else(|| "no task was started".to_owned())
}

fn check_agent_never_started(
    world: &mut SecureWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let refused = refused_run(world)?;
    let fleet = world.fleet()?;
    let records = fleet.records_folder();
    wait_for(CLAIM_LIMIT, "the task to fail", || {
        let starts = read_agent_starts(records, &refused.step.agent_key)?;
        if !starts.is_empty() {
            return Err("the agent started".to_owned());
        }
        let run = show_run(fleet, &refused.run_id)?;
        Ok((run["status"] == FAILED_STATUS).then_some(()))
    })
}

fn check_told(world: &mut SecureWorld, expected: &str) -> Result<(), String> {
    let refused = refused_run(world)?;
    let run = show_run(world.fleet()?, &refused.run_id)?;
    let reason = run["failure"]["reason"].as_str().unwrap_or_default();
    if !reason.contains(expected) {
        return Err(format!("the task failed because {reason:?}"));
    }
    Ok(())
}

fn check_open_network_told(
    world: &mut SecureWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    check_told(world, OPEN_NETWORK_REASON)
}

fn check_lending_told(
    world: &mut SecureWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    check_told(world, LENDING_REASON)
}

pub const SANDBOX_LIMIT_STEPS: &[StepDefinition<SecureWorld>] = &[
    StepDefinition {
        pattern: "the runner {string} runs agents only {string}",
        handler: choose_agent_place,
    },
    StepDefinition {
        pattern: "the sandbox of {string} can reach only the allowed hosts",
        handler: check_only_allowed_sites,
    },
    StepDefinition {
        pattern: "the sandbox of {string} can reach neither {string} nor \
                  its home network",
        handler: check_nothing_near_by,
    },
    StepDefinition {
        pattern: "nothing of the sandbox is left after the task",
        handler: check_nothing_left,
    },
    StepDefinition {
        pattern: "its sandboxes cannot be cut off from the network",
        handler: leave_network_open,
    },
    StepDefinition {
        pattern: "its sandboxes would get to use the SSH keys of {string}",
        handler: lend_the_keys,
    },
    StepDefinition {
        pattern: "the task {string} starts on it",
        handler: start_task_on_runner,
    },
    StepDefinition {
        pattern: "the agent never starts",
        handler: check_agent_never_started,
    },
    StepDefinition {
        pattern: "the task says that the reachable sites cannot be limited",
        handler: check_open_network_told,
    },
    StepDefinition {
        pattern: "the task says that the sandbox would lend something",
        handler: check_lending_told,
    },
];
