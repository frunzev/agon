use std::fs;
use std::io::ErrorKind;
use std::net::TcpListener;
use std::path::PathBuf;

use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;

use crate::support::error_description::describe;
use crate::support::requirements::fleet_text::contains_text;
use crate::support::requirements::fleet_work::{
    CLAIM_LIMIT, ask_agent_to_probe, release_agent,
};
use crate::support::requirements::link_steps::require_name;
use crate::support::requirements::machine_identities::find_identity_file;
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::secure_world::{
    SandboxProbe, SecureWorld, pair_named_runner,
};
use crate::support::requirements::watched_runs::start_run_on;
use crate::support::waiting::wait_for;

const LOOPBACK_ADDRESS: &str = "127.0.0.1:0";
const HOME_FILE_NAME: &str = "notes.txt";
const PROBES_FOLDER_NAME: &str = "probes";
const PROBES_DONE_FILE_NAME: &str = "done";
const HOME_FILE_PROBE: &str = "home-file";
const HOME_LISTING_PROBE: &str = "home-listing";
const RUNNER_FILE_PROBE: &str = "runner-file";
const OWN_FOLDER_PROBE: &str = "own-folder-written";
const ALLOWED_ANSWER_PROBE: &str = "allowed-answer";
const REFUSED_ANSWER_PROBE: &str = "refused-answer";
const REFUSED_HOST: &str = "refused.example";
const REFUSED_ANSWER: &str = "403";

fn pair_fresh_runner(
    world: &mut SecureWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.fresh_runner = Some(pair_named_runner(world, captures)?);
    Ok(())
}

pub fn fresh_runner_name(world: &SecureWorld) -> Result<String, String> {
    let fresh = world.fresh_runner.clone();
    fresh.ok_or_else(|| "no runner was just paired".to_owned())
}

fn plant_home_file(
    world: &mut SecureWorld,
    runner_name: &str,
) -> Result<String, String> {
    let fleet = world.fleet()?;
    let home = fleet.runner(runner_name)?.home.path().to_path_buf();
    let home_file_text = format!("private notes of {runner_name}");
    let home_file = home.join(HOME_FILE_NAME);
    fs::write(home_file, &home_file_text).map_err(describe)?;
    Ok(home_file_text)
}

fn run_probing_task(
    world: &mut SecureWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = captured(captures, 0)?;
    let runner_name = fresh_runner_name(world)?;
    let step = world.plan_step();
    let allowed_host = world.allowed_site().host;
    let home_file_text = plant_home_file(world, &runner_name)?;
    let forbidden_host =
        TcpListener::bind(LOOPBACK_ADDRESS).map_err(describe)?;
    let forbidden_address = forbidden_host.local_addr().map_err(describe)?;
    let fleet = world.fleet()?;
    let runner_key_path =
        find_identity_file(&fleet.runner_data_folder(&runner_name)?)?;
    let runner_secret = fs::read(&runner_key_path).map_err(describe)?;
    let request_text = format!(
        "{forbidden_address}\n{allowed_host}\n\
         {HOME_FILE_NAME}\n{}\n{REFUSED_HOST}\n",
        runner_key_path.display()
    );
    ask_agent_to_probe(fleet, &step.agent_key, &request_text)?;
    start_run_on(fleet, &runner_name, &title, step.clone())?;
    let probes = fleet.records_folder().join(&step.agent_key);
    let done = probes.join(PROBES_FOLDER_NAME).join(PROBES_DONE_FILE_NAME);
    wait_for(CLAIM_LIMIT, "the agent to try its sandbox", || {
        Ok(done.exists().then_some(()))
    })?;
    release_agent(fleet, &step.agent_key)?;
    world.sandbox_probe = Some(SandboxProbe {
        runner_name,
        step,
        home_file_name: HOME_FILE_NAME.to_owned(),
        home_file_text,
        runner_secret,
        forbidden_host,
    });
    Ok(())
}

fn probe_of(world: &SecureWorld) -> Result<&SandboxProbe, String> {
    let probe = world.sandbox_probe.as_ref();
    probe.ok_or_else(|| "the agent ran no task".to_owned())
}

fn probe_path(
    world: &mut SecureWorld,
    probe_name: &str,
) -> Result<PathBuf, String> {
    let agent_key = probe_of(world)?.step.agent_key.clone();
    let records = world.fleet()?.records_folder().join(agent_key);
    Ok(records.join(PROBES_FOLDER_NAME).join(probe_name))
}

fn read_probe(
    world: &mut SecureWorld,
    probe_name: &str,
) -> Result<Vec<u8>, String> {
    let path = probe_path(world, probe_name)?;
    match fs::read(path) {
        Ok(probe_bytes) => Ok(probe_bytes),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(describe(error)),
    }
}

fn check_own_sandbox(
    world: &mut SecureWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    if !probe_path(world, OWN_FOLDER_PROBE)?.exists() {
        return Err("the agent could not work in its own folder".to_owned());
    }
    let runner_file = read_probe(world, RUNNER_FILE_PROBE)?;
    let runner_secret = probe_of(world)?.runner_secret.clone();
    if runner_file == runner_secret {
        return Err("the agent read the runner's own key file".to_owned());
    }
    Ok(())
}

fn check_home_unreadable(
    world: &mut SecureWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let probe = probe_of(world)?;
    require_name(&captured(captures, 0)?, &probe.runner_name)?;
    let home_file_name = probe.home_file_name.clone();
    let home_file_text = probe.home_file_text.clone();
    let home_file = read_probe(world, HOME_FILE_PROBE)?;
    if contains_text(&home_file, &home_file_text) {
        return Err("the agent read a file in the home folder".to_owned());
    }
    let home_listing = read_probe(world, HOME_LISTING_PROBE)?;
    if contains_text(&home_listing, &home_file_name) {
        return Err("the agent listed the home folder".to_owned());
    }
    Ok(())
}

fn check_only_allowed_hosts(
    world: &mut SecureWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let allowed_answer = read_probe(world, ALLOWED_ANSWER_PROBE)?;
    let allowed_answer = String::from_utf8_lossy(&allowed_answer);
    let allowed_site = world.allowed_site();
    if !allowed_site.answers.contains(&allowed_answer.as_ref()) {
        let host = allowed_site.host;
        return Err(format!("{host} answered {allowed_answer:?}"));
    }
    let refused_answer = read_probe(world, REFUSED_ANSWER_PROBE)?;
    let refused_answer = String::from_utf8_lossy(&refused_answer);
    if refused_answer != REFUSED_ANSWER {
        return Err(format!("{REFUSED_HOST} answered {refused_answer:?}"));
    }
    let forbidden_host = &probe_of(world)?.forbidden_host;
    let forbidden_address = forbidden_host.local_addr().map_err(describe)?;
    forbidden_host.set_nonblocking(true).map_err(describe)?;
    match forbidden_host.accept() {
        Ok(_connection) => Err(format!(
            "the agent reached {forbidden_address}, which is not allowed"
        )),
        Err(error) if error.kind() == ErrorKind::WouldBlock => Ok(()),
        Err(error) => Err(describe(error)),
    }
}

pub const PROTECTION_STEPS: &[StepDefinition<SecureWorld>] = &[
    StepDefinition {
        pattern: "the runner {string} was just paired with no settings \
                  changed",
        handler: pair_fresh_runner,
    },
    StepDefinition {
        pattern: "it runs the task {string}",
        handler: run_probing_task,
    },
    StepDefinition {
        pattern: "the agent runs in a sandbox of its own",
        handler: check_own_sandbox,
    },
    StepDefinition {
        pattern: "the agent cannot read the home folder of {string}",
        handler: check_home_unreadable,
    },
    StepDefinition {
        pattern: "the agent can reach only the allowed hosts",
        handler: check_only_allowed_hosts,
    },
];
